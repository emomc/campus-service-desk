# 校务服务台

校园工单系统的全栈骨架：

- `web/`：SvelteKit 3 + Svelte 5，SSR/Node 运行时，包含登录、工单、成员、审计和 SSE 实时刷新。
- `api/`：Rust + Axum + Tokio 无状态 API，包含 JWT Cookie 会话、RBAC、审计、Redis 缓存、NATS JetStream 事件和可配置 AI 网关。
- `infra/`：PostgreSQL 主库与只读副本、PgBouncer、Redis、NATS JetStream，以及可选 Caddy HTTP/1.1、HTTP/2、HTTP/3 边缘入口。

## 本地启动

1. 复制配置并修改本地密码：

   ```powershell
   Copy-Item .env.example .env
   ```

2. 确认 Docker Desktop 已启动，然后启动依赖和应用：

   ```powershell
   docker compose --profile edge up --build
   ```

3. 访问 `https://localhost:9443`。这是本地 Caddy TLS 入口，浏览器首次访问会提示接受 Caddy 的本地 CA。

默认管理员由 `.env` 中的 `BOOTSTRAP_ADMIN_*` 创建。首次部署务必替换示例密码、`JWT_SECRET` 和数据库密码，并把 `COOKIE_SECURE=true`。

## 生产边界

学校认可的 CDN、WAF 和负载均衡应放在 Caddy/Ingress 之前，由学校网络团队提供证书、域名、源站白名单和健康检查策略。应用容器保持无状态，持久化数据只放在 PostgreSQL、Redis 和 NATS 的受控存储中；PostgreSQL 主从示例用于开发和演示，生产环境仍需接入学校认可的备份、故障转移、监控和密钥管理方案。

## 检查命令

```powershell
Push-Location web
npm run check
npm run build
Pop-Location

docker compose --env-file .env.example config --quiet
```
