use std::{env, net::SocketAddr, str::FromStr, time::Duration};

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand_core::OsRng;
use redis::{AsyncCommands, aio::ConnectionManager};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};
use tokio::{net::TcpStream, sync::broadcast};
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};
use tracing::{error, info, warn};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    write_db: PgPool,
    read_db: PgPool,
    cache: ConnectionManager,
    events: async_nats::jetstream::Context,
    live_events: broadcast::Sender<String>,
    jwt_secret: String,
    cookie_secure: bool,
    ai: Option<AiConfig>,
    http: reqwest::Client,
}

#[derive(Clone)]
struct AiConfig {
    base_url: String,
    api_key: String,
    model: String,
}

#[derive(Debug)]
struct ApiError(StatusCode, String);

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self(status, message.into())
    }

    fn unauthorized() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "请先登录")
    }

    fn forbidden() -> Self {
        Self::new(StatusCode::FORBIDDEN, "没有执行此操作的权限")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(json!({ "error": self.1 }));
        (self.0, body).into_response()
    }
}

type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    name: String,
    role: String,
    exp: usize,
}

#[derive(Debug, Clone, Serialize)]
struct UserSummary {
    id: Uuid,
    email: String,
    display_name: String,
    role: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    password_hash: String,
    display_name: String,
    role: String,
    created_at: DateTime<Utc>,
}

impl From<UserRow> for UserSummary {
    fn from(row: UserRow) -> Self {
        Self {
            id: row.id,
            email: row.email,
            display_name: row.display_name,
            role: row.role,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
struct Ticket {
    id: Uuid,
    ticket_key: String,
    title: String,
    description: String,
    requester_name: String,
    requester_email: String,
    assignee: Option<String>,
    category: String,
    status: String,
    priority: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct LoginInput {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct NewUserInput {
    email: String,
    display_name: String,
    password: String,
    role: String,
}

#[derive(Debug, Deserialize)]
struct NewTicketInput {
    title: String,
    description: String,
    requester_name: String,
    requester_email: String,
    category: String,
    priority: String,
}

#[derive(Debug, Deserialize)]
struct TicketFilter {
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StatusInput {
    status: String,
}

#[derive(Debug, Deserialize)]
struct AiDraftInput {
    title: String,
    description: String,
}

#[derive(Debug, Serialize, FromRow)]
struct AuditLog {
    id: i64,
    actor_id: Option<Uuid>,
    action: String,
    resource_type: String,
    resource_id: Option<String>,
    details: Value,
    created_at: DateTime<Utc>,
    actor_name: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    if env::args().nth(1).as_deref() == Some("healthcheck") {
        TcpStream::connect("127.0.0.1:8080").await?;
        return Ok(());
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "helpdesk_api=info,tower_http=info".into()),
        )
        .init();

    let jwt_secret = env::var("JWT_SECRET")?;
    if jwt_secret.len() < 32 {
        anyhow::bail!("JWT_SECRET must contain at least 32 bytes");
    }

    let write_db = connect_pool(&env::var("DATABASE_URL")?).await?;
    let read_db = connect_pool(
        &env::var("READ_DATABASE_URL").unwrap_or_else(|_| env::var("DATABASE_URL").unwrap()),
    )
    .await?;

    // Run migrations on a direct PostgreSQL connection. Transaction-pool PgBouncer
    // is intentionally used for request traffic, but migration advisory locks
    // must remain on one backend connection for the whole migrator run.
    let migration_url =
        env::var("MIGRATIONS_DATABASE_URL").unwrap_or_else(|_| env::var("DATABASE_URL").unwrap());
    let migration_db = connect_pool(&migration_url).await?;
    sqlx::migrate!("./migrations").run(&migration_db).await?;
    migration_db.close().await;

    bootstrap_admin(&write_db).await?;

    let redis_client = redis::Client::open(env::var("REDIS_URL")?)?;
    let cache = ConnectionManager::new(redis_client).await?;

    let nats = async_nats::connect(env::var("NATS_URL")?).await?;
    let mut subscription = nats.subscribe("tickets.>".to_string()).await?;
    let events = async_nats::jetstream::new(nats.clone());
    events
        .get_or_create_stream(async_nats::jetstream::stream::Config {
            name: "HELPDESK_EVENTS".to_string(),
            subjects: vec!["tickets.>".to_string()],
            ..Default::default()
        })
        .await?;

    let (live_events, _) = broadcast::channel(128);
    let event_sender = live_events.clone();
    tokio::spawn(async move {
        while let Some(message) = subscription.next().await {
            let payload = String::from_utf8_lossy(&message.payload).to_string();
            let _ = event_sender.send(payload);
        }
    });
    let ai = match (
        env::var("AI_BASE_URL").ok().filter(|value| !value.is_empty()),
        env::var("AI_API_KEY").ok().filter(|value| !value.is_empty()),
        env::var("AI_MODEL").ok().filter(|value| !value.is_empty()),
    ) {
        (Some(base_url), Some(api_key), Some(model)) => Some(AiConfig {
            base_url,
            api_key,
            model,
        }),
        _ => None,
    };

    let state = AppState {
        write_db,
        read_db,
        cache,
        events,
        live_events,
        jwt_secret,
        cookie_secure: env::var("COOKIE_SECURE")
            .map(|value| value.eq_ignore_ascii_case("true"))
            .unwrap_or(false),
        ai,
        http: reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?,
    };

    let app = Router::new()
        .route("/healthz", get(health))
        .route("/readyz", get(ready))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(me))
        .route("/api/users", get(list_users).post(create_user))
        .route("/api/tickets", get(list_tickets).post(create_ticket))
        .route("/api/tickets/{id}/status", axum::routing::patch(update_ticket_status))
        .route("/api/audit", get(list_audit))
        .route("/api/events", get(ticket_events))
        .route("/api/ai/draft", post(ai_draft))
        .layer(RequestBodyLimitLayer::new(1024 * 64))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("APP_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()?;
    let address = SocketAddr::from_str(&format!("{host}:{port}"))?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    info!(%address, "API listening");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn connect_pool(url: &str) -> anyhow::Result<PgPool> {
    let options = sqlx::postgres::PgConnectOptions::from_str(url)?.statement_cache_capacity(0);
    Ok(PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(10))
        .connect_with(options)
        .await?)
}

async fn bootstrap_admin(pool: &PgPool) -> anyhow::Result<()> {
    let email = env::var("BOOTSTRAP_ADMIN_EMAIL")?.to_ascii_lowercase();
    let password = env::var("BOOTSTRAP_ADMIN_PASSWORD")?;
    let name = env::var("BOOTSTRAP_ADMIN_NAME").unwrap_or_else(|_| "系统管理员".to_string());
    if password.len() < 12 {
        anyhow::bail!("BOOTSTRAP_ADMIN_PASSWORD must contain at least 12 characters");
    }

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|error| anyhow::Error::msg(error.to_string()))?
        .to_string();

    sqlx::query(
        "INSERT INTO users (email, password_hash, display_name, role) \
         VALUES ($1, $2, $3, 'admin') ON CONFLICT (email) DO NOTHING",
    )
    .bind(email)
    .bind(password_hash)
    .bind(name)
    .execute(pool)
    .await?;
    Ok(())
}

async fn health() -> &'static str {
    "ok"
}

async fn ready(State(state): State<AppState>) -> ApiResult<&'static str> {
    sqlx::query("SELECT 1")
        .execute(&state.write_db)
        .await
        .map_err(|_| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "主数据库不可用"))?;
    sqlx::query("SELECT 1")
        .execute(&state.read_db)
        .await
        .map_err(|_| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "只读副本不可用"))?;
    Ok("ready")
}

async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> ApiResult<(HeaderMap, Json<UserSummary>)> {
    let email = input.email.trim().to_ascii_lowercase();
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, display_name, role, created_at \
         FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(&state.write_db)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| ApiError::new(StatusCode::UNAUTHORIZED, "邮箱或密码错误"))?;

    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "账号凭据无效"))?;
    Argon2::default()
        .verify_password(input.password.as_bytes(), &parsed_hash)
        .map_err(|_| ApiError::new(StatusCode::UNAUTHORIZED, "邮箱或密码错误"))?;

    let token = issue_token(&state, &user)?;
    let cookie = session_cookie(&token, state.cookie_secure);
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal_error)?,
    );
    Ok((headers, Json(user.into())))
}

async fn logout(State(state): State<AppState>) -> ApiResult<(HeaderMap, StatusCode)> {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&session_cookie("", state.cookie_secure).replace("Max-Age=28800", "Max-Age=0"))
            .map_err(internal_error)?,
    );
    Ok((headers, StatusCode::NO_CONTENT))
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Claims>> {
    Ok(Json(authenticate(&headers, &state.jwt_secret)?))
}

async fn list_users(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<UserSummary>>> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_role(&claims, &["admin"])?;

    let rows = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, display_name, role, created_at \
         FROM users ORDER BY created_at DESC LIMIT 200",
    )
    .fetch_all(&state.read_db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows.into_iter().map(UserSummary::from).collect()))
}

async fn create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<NewUserInput>,
) -> ApiResult<(StatusCode, Json<UserSummary>)> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_role(&claims, &["admin"])?;

    let email = input.email.trim().to_ascii_lowercase();
    let display_name = input.display_name.trim();
    if !email.contains('@') || display_name.is_empty() || input.password.len() < 12 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "请提供有效邮箱、姓名及至少 12 位密码",
        ));
    }
    if !["admin", "agent", "viewer"].contains(&input.role.as_str()) {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "角色无效"));
    }

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(input.password.as_bytes(), &salt)
        .map_err(internal_error)?
        .to_string();
    let mut tx = state.write_db.begin().await.map_err(internal_error)?;
    let user = sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (email, password_hash, display_name, role) \
         VALUES ($1, $2, $3, $4) \
         RETURNING id, email, password_hash, display_name, role, created_at",
    )
    .bind(&email)
    .bind(password_hash)
    .bind(display_name)
    .bind(&input.role)
    .fetch_one(&mut *tx)
    .await
    .map_err(database_error)?;
    write_audit(
        &mut tx,
        &claims,
        "user.created",
        "user",
        user.id.to_string(),
        json!({ "email": user.email, "role": user.role }),
    )
    .await?;
    tx.commit().await.map_err(internal_error)?;
    Ok((StatusCode::CREATED, Json(user.into())))
}

async fn list_tickets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<TicketFilter>,
) -> ApiResult<Json<Vec<Ticket>>> {
    authenticate(&headers, &state.jwt_secret)?;
    if let Some(status) = &filter.status {
        validate_status(status)?;
    }

    let cache_key = format!(
        "helpdesk:tickets:{}",
        filter.status.as_deref().unwrap_or("all")
    );
    let mut cache = state.cache.clone();
    if let Ok(Some(cached)) = cache.get::<_, Option<String>>(&cache_key).await {
        if let Ok(tickets) = serde_json::from_str::<Vec<Ticket>>(&cached) {
            return Ok(Json(tickets));
        }
    }

    let tickets = sqlx::query_as::<_, Ticket>(
        "SELECT id, ticket_key, title, description, requester_name, requester_email, \
         assignee, category, status, priority, created_at, updated_at \
         FROM tickets WHERE ($1::text IS NULL OR status = $1) \
         ORDER BY updated_at DESC LIMIT 200",
    )
    .bind(filter.status.as_deref())
    .fetch_all(&state.read_db)
    .await
    .map_err(internal_error)?;

    if let Ok(serialized) = serde_json::to_string(&tickets) {
        let _: redis::RedisResult<()> = cache.set_ex(&cache_key, serialized, 15).await;
    }
    Ok(Json(tickets))
}

async fn create_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<NewTicketInput>,
) -> ApiResult<(StatusCode, Json<Ticket>)> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_role(&claims, &["admin", "agent"])?;

    let title = input.title.trim();
    let description = input.description.trim();
    let requester_name = input.requester_name.trim();
    let requester_email = input.requester_email.trim().to_ascii_lowercase();
    let category = input.category.trim();
    if title.is_empty()
        || title.len() > 180
        || description.is_empty()
        || description.len() > 8000
        || requester_name.is_empty()
        || !requester_email.contains('@')
        || category.is_empty()
        || category.len() > 60
    {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "工单信息不完整或超出长度限制"));
    }
    if !["low", "normal", "high", "urgent"].contains(&input.priority.as_str()) {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "优先级无效"));
    }

    let mut tx = state.write_db.begin().await.map_err(internal_error)?;
    let sequence: i64 = sqlx::query_scalar("SELECT nextval('ticket_number_seq')")
        .fetch_one(&mut *tx)
        .await
        .map_err(internal_error)?;
    let ticket_key = format!("HD-{sequence:04}");
    let ticket = sqlx::query_as::<_, Ticket>(
        "INSERT INTO tickets \
         (ticket_key, title, description, requester_name, requester_email, category, priority) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, ticket_key, title, description, requester_name, requester_email, \
         assignee, category, status, priority, created_at, updated_at",
    )
    .bind(&ticket_key)
    .bind(title)
    .bind(description)
    .bind(requester_name)
    .bind(requester_email)
    .bind(category)
    .bind(&input.priority)
    .fetch_one(&mut *tx)
    .await
    .map_err(internal_error)?;
    write_audit(
        &mut tx,
        &claims,
        "ticket.created",
        "ticket",
        ticket.id.to_string(),
        json!({ "ticket_key": ticket.ticket_key, "priority": ticket.priority }),
    )
    .await?;
    tx.commit().await.map_err(internal_error)?;

    invalidate_ticket_cache(&state).await;
    publish_event(&state, "tickets.created", &ticket).await;
    Ok((StatusCode::CREATED, Json(ticket)))
}

async fn update_ticket_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<StatusInput>,
) -> ApiResult<Json<Ticket>> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_role(&claims, &["admin", "agent"])?;
    validate_status(&input.status)?;

    let mut tx = state.write_db.begin().await.map_err(internal_error)?;
    let ticket = sqlx::query_as::<_, Ticket>(
        "UPDATE tickets SET status = $2, updated_at = now() \
         WHERE id = $1 \
         RETURNING id, ticket_key, title, description, requester_name, requester_email, \
         assignee, category, status, priority, created_at, updated_at",
    )
    .bind(id)
    .bind(&input.status)
    .fetch_optional(&mut *tx)
    .await
    .map_err(internal_error)?
    .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "找不到此工单"))?;
    write_audit(
        &mut tx,
        &claims,
        "ticket.status_changed",
        "ticket",
        ticket.id.to_string(),
        json!({ "status": ticket.status }),
    )
    .await?;
    tx.commit().await.map_err(internal_error)?;

    invalidate_ticket_cache(&state).await;
    publish_event(&state, "tickets.updated", &ticket).await;
    Ok(Json(ticket))
}

async fn list_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<AuditLog>>> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_role(&claims, &["admin"])?;

    let rows = sqlx::query_as::<_, AuditLog>(
        "SELECT a.id, a.actor_id, a.action, a.resource_type, a.resource_id, a.details, \
         a.created_at, u.display_name AS actor_name \
         FROM audit_logs a LEFT JOIN users u ON u.id = a.actor_id \
         ORDER BY a.created_at DESC LIMIT 200",
    )
    .fetch_all(&state.read_db)
    .await
    .map_err(internal_error)?;
    Ok(Json(rows))
}

async fn ticket_events(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>>> {
    authenticate(&headers, &state.jwt_secret)?;
    let mut receiver = state.live_events.subscribe();
    let stream = async_stream::stream! {
        loop {
            match receiver.recv().await {
                Ok(payload) => yield Ok(Event::default().event("ticket").data(payload)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    };
    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(20))
            .text("keep-alive"),
    ))
}

async fn ai_draft(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<AiDraftInput>,
) -> ApiResult<Json<Value>> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_role(&claims, &["admin", "agent"])?;
    let config = state.ai.as_ref().ok_or_else(|| {
        ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "AI 网关尚未配置服务提供方")
    })?;
    if input.title.trim().is_empty() || input.description.trim().is_empty() {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "请提供工单标题和描述"));
    }

    let endpoint = if config.base_url.ends_with("/chat/completions") {
        config.base_url.clone()
    } else {
        format!("{}/chat/completions", config.base_url.trim_end_matches('/'))
    };
    let response = state
        .http
        .post(endpoint)
        .bearer_auth(&config.api_key)
        .json(&json!({
            "model": config.model,
            "messages": [
                {
                    "role": "system",
                    "content": "请用中文为校园 IT 工单生成简明的处理建议，标出排查步骤和需要确认的信息。不要声称已经执行任何操作。"
                },
                {
                    "role": "user",
                    "content": format!("标题：{}\n描述：{}", input.title.trim(), input.description.trim())
                }
            ],
            "temperature": 0.2
        }))
        .send()
        .await
        .map_err(|error| {
            error!(%error, "AI provider request failed");
            ApiError::new(StatusCode::BAD_GATEWAY, "AI 服务暂时不可用")
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(internal_error)?;
    if !status.is_success() {
        warn!(%status, "AI provider returned a non-success status");
        return Err(ApiError::new(StatusCode::BAD_GATEWAY, "AI 服务返回错误"));
    }
    let draft = body
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::new(StatusCode::BAD_GATEWAY, "AI 服务响应格式无效"))?;
    Ok(Json(json!({ "draft": draft })))
}

async fn write_audit(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    claims: &Claims,
    action: &str,
    resource_type: &str,
    resource_id: String,
    details: Value,
) -> ApiResult<()> {
    let actor_id = Uuid::parse_str(&claims.sub).map_err(internal_error)?;
    sqlx::query(
        "INSERT INTO audit_logs (actor_id, action, resource_type, resource_id, details) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(actor_id)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(details)
    .execute(&mut **tx)
    .await
    .map_err(internal_error)?;
    Ok(())
}

async fn invalidate_ticket_cache(state: &AppState) {
    let mut cache = state.cache.clone();
    let _: redis::RedisResult<usize> = cache.del("helpdesk:tickets:all").await;
    for status in ["open", "in_progress", "waiting", "resolved"] {
        let key = format!("helpdesk:tickets:{status}");
        let _: redis::RedisResult<usize> = cache.del(key).await;
    }
}

async fn publish_event(state: &AppState, subject: &str, ticket: &Ticket) {
    let payload = match serde_json::to_vec(ticket) {
        Ok(payload) => payload,
        Err(error) => {
            warn!(%error, "failed to serialize ticket event");
            return;
        }
    };
    match state
        .events
        .publish(subject.to_string(), payload.into())
        .await
    {
        Ok(ack) => {
            if let Err(error) = ack.await {
                warn!(%error, "JetStream acknowledgement failed");
            }
        }
        Err(error) => warn!(%error, "JetStream publish failed"),
    }
}

fn issue_token(state: &AppState, user: &UserRow) -> ApiResult<String> {
    let claims = Claims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        name: user.display_name.clone(),
        role: user.role.clone(),
        exp: (Utc::now() + chrono::Duration::hours(8)).timestamp() as usize,
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(internal_error)
}

fn session_cookie(token: &str, secure: bool) -> String {
    let secure_attribute = if secure { "; Secure" } else { "" };
    format!(
        "helpdesk_session={token}; HttpOnly; Path=/; SameSite=Lax; Max-Age=28800{secure_attribute}"
    )
}

fn authenticate(headers: &HeaderMap, secret: &str) -> ApiResult<Claims> {
    let cookie = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value.split(';').find_map(|part| {
                part.trim()
                    .strip_prefix("helpdesk_session=")
                    .map(str::to_string)
            })
        })
        .ok_or_else(ApiError::unauthorized)?;
    let token = decode::<Claims>(
        &cookie,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| ApiError::unauthorized())?;
    Ok(token.claims)
}

fn require_role(claims: &Claims, allowed: &[&str]) -> ApiResult<()> {
    if allowed.contains(&claims.role.as_str()) {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}

fn validate_status(status: &str) -> ApiResult<()> {
    if ["open", "in_progress", "waiting", "resolved"].contains(&status) {
        Ok(())
    } else {
        Err(ApiError::new(StatusCode::BAD_REQUEST, "工单状态无效"))
    }
}

fn internal_error(error: impl std::fmt::Display) -> ApiError {
    error!(%error, "request failed");
    ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "服务暂时不可用")
}

fn database_error(error: sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(database_error) = &error {
        if database_error.code().as_deref() == Some("23505") {
            return ApiError::new(StatusCode::CONFLICT, "此邮箱已存在");
        }
    }
    internal_error(error)
}

