<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Activity, ArrowUpRight, CalendarDays, Check, ChevronDown, CircleAlert, CircleCheck,
		Clock3, Filter, Headphones, Inbox, LogOut, MapPinned, Plus, RefreshCw, Search, ShieldCheck,
		Sparkles, Users, Wrench, X
	} from 'lucide-svelte';
	import ControlRoom from '#lib/components/ControlRoom.svelte';

	type Role = 'admin' | 'agent' | 'viewer';
	type User = { id: string; email: string; display_name: string; role: Role; created_at: string };
	type Status = 'open' | 'in_progress' | 'waiting' | 'resolved';
	type Priority = 'low' | 'normal' | 'high' | 'urgent';
	type Ticket = {
		id: string; ticket_key: string; title: string; description: string;
		requester_name: string; requester_email: string; assignee: string | null;
		category: string; status: Status; priority: Priority; created_at: string; updated_at: string;
	};
	type AuditLog = {
		id: number; actor_name: string | null; action: string; resource_type: string;
		resource_id: string | null; details: Record<string, unknown>; created_at: string;
	};
	type View = 'campus' | 'tickets' | 'users' | 'audit';

	const statuses: { id: Status | 'all'; label: string }[] = [
		{ id: 'all', label: '全部工单' }, { id: 'open', label: '待处理' },
		{ id: 'in_progress', label: '处理中' }, { id: 'waiting', label: '等待回复' },
		{ id: 'resolved', label: '已解决' }
	];
	const statusLabel: Record<Status, string> = {
		open: '待处理', in_progress: '处理中', waiting: '等待回复', resolved: '已解决'
	};
	const priorityLabel: Record<Priority, string> = {
		low: '低', normal: '普通', high: '高', urgent: '紧急'
	};
	const roleLabel: Record<Role, string> = {
		admin: '管理员', agent: '处理人员', viewer: '只读成员'
	};
	const categories = ['账号与权限', '网络与连接', '教学设备', '软件与应用', '其他'];

	let user = $state<User | null>(null);
	let tickets = $state<Ticket[]>([]);
	let users = $state<User[]>([]);
	let auditLogs = $state<AuditLog[]>([]);
	let selectedTicket = $state<Ticket | null>(null);
	let view = $state<View>('campus');
	let statusFilter = $state<Status | 'all'>('all');
	let search = $state('');
	let loading = $state(true);
	let busy = $state(false);
	let pageError = $state('');
	let formError = $state('');
	let notice = $state('');
	let eventsConnected = $state(false);
	let createTicketOpen = $state(false);
	let createUserOpen = $state(false);
	let aiBusy = $state(false);
	let aiDraft = $state('');
	let mobileNavOpen = $state(false);
	let loginEmail = $state('');
	let loginPassword = $state('');
	let ticketForm = $state({
		title: '', description: '', requester_name: '', requester_email: '',
		category: categories[0], priority: 'normal' as Priority
	});
	let userForm = $state({
		email: '', display_name: '', password: '', role: 'agent' as Role
	});
	let source: EventSource | null = null;

	const isAdmin = $derived(user?.role === 'admin');
	const isStaff = $derived(user?.role === 'admin' || user?.role === 'agent');
	const shownTickets = $derived(tickets.filter((ticket) => {
		const matchesStatus = statusFilter === 'all' || ticket.status === statusFilter;
		const q = search.trim().toLocaleLowerCase();
		const matchesSearch = !q || [
			ticket.ticket_key, ticket.title, ticket.requester_name, ticket.requester_email, ticket.category
		].some((item) => item.toLocaleLowerCase().includes(q));
		return matchesStatus && matchesSearch;
	}));
	const openCount = $derived(tickets.filter((item) => item.status === 'open').length);
	const activeCount = $derived(tickets.filter((item) => item.status === 'in_progress').length);
	const waitingCount = $derived(tickets.filter((item) => item.status === 'waiting').length);
	const urgentCount = $derived(tickets.filter((item) => item.priority === 'urgent').length);

	onMount(() => {
		void restoreSession();
		return () => source?.close();
	});

	async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
		const response = await fetch(`/api${path}`, {
			credentials: 'same-origin',
			...init,
			headers: { ...(init.body ? { 'Content-Type': 'application/json' } : {}), ...init.headers }
		});
		if (!response.ok) {
			const body = await response.json().catch(() => ({})) as { error?: string };
			throw new Error(body.error || `请求失败 (${response.status})`);
		}
		if (response.status === 204) return undefined as T;
		return await response.json() as T;
	}

	function messageOf(error: unknown) {
		return error instanceof Error ? error.message : '操作失败，请稍后重试';
	}

	async function restoreSession() {
		try {
			const claims = await api<{ sub: string; email: string; name: string; role: Role }>('/auth/me');
			user = { id: claims.sub, email: claims.email, display_name: claims.name, role: claims.role, created_at: '' };
			view = claims.role === 'viewer' ? 'tickets' : 'campus';
			await loadCurrentView();
			connectEvents();
		} catch (error) {
			if (error instanceof TypeError) pageError = '无法连接 API 服务，请确认后端和数据库已启动。';
		} finally {
			loading = false;
		}
	}

	async function login(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		pageError = '';
		try {
			user = await api<User>('/auth/login', {
				method: 'POST',
				body: JSON.stringify({ email: loginEmail.trim(), password: loginPassword })
			});
			view = user.role === 'viewer' ? 'tickets' : 'campus';
			loginPassword = '';
			await loadCurrentView();
			connectEvents();
		} catch (error) {
			pageError = messageOf(error);
		} finally {
			busy = false;
		}
	}

	async function logout() {
		try { await api('/auth/logout', { method: 'POST' }); } catch { /* Keep local logout available. */ }
		source?.close();
		source = null;
		user = null;
		tickets = [];
		users = [];
		auditLogs = [];
		selectedTicket = null;
	}

	async function loadCurrentView() {
		pageError = '';
		try {
			if (view === 'tickets' || view === 'campus') tickets = await api<Ticket[]>('/tickets');
			else if (view === 'users' && isAdmin) users = await api<User[]>('/users');
			else if (view === 'audit' && isAdmin) auditLogs = await api<AuditLog[]>('/audit');
		} catch (error) {
			pageError = messageOf(error);
		}
	}

	async function setView(next: View) {
		if ((next === 'users' || next === 'audit') && !isAdmin) return;
		view = next;
		selectedTicket = null;
		mobileNavOpen = false;
		await loadCurrentView();
	}

	function openControlTicket(ticket?: Ticket, category?: string, status?: Status | 'all') {
		view = 'tickets';
		statusFilter = status || 'all';
		search = category || '';
		selectedTicket = ticket || null;
		aiDraft = '';
		mobileNavOpen = false;
		void loadCurrentView();
	}

	function connectEvents() {
		source?.close();
		source = new EventSource('/api/events');
		eventsConnected = false;
		source.onopen = () => eventsConnected = true;
		source.addEventListener('ticket', () => {
			if (view === 'tickets' || view === 'campus') void loadCurrentView();
		});
		source.onerror = () => {
			eventsConnected = false;
			notice = '实时连接中断，正在重新连接';
			window.setTimeout(() => notice = '', 3500);
		};
	}

	async function submitTicket(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		formError = '';
		try {
			const created = await api<Ticket>('/tickets', { method: 'POST', body: JSON.stringify(ticketForm) });
			ticketForm = {
				title: '', description: '', requester_name: user?.display_name || '',
				requester_email: user?.email || '', category: categories[0], priority: 'normal'
			};
			createTicketOpen = false;
			statusFilter = 'all';
			await loadCurrentView();
			selectedTicket = created;
			notify(`工单 ${created.ticket_key} 已创建`);
		} catch (error) {
			formError = messageOf(error);
		} finally {
			busy = false;
		}
	}

	async function submitUser(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		formError = '';
		try {
			await api<User>('/users', { method: 'POST', body: JSON.stringify(userForm) });
			userForm = { email: '', display_name: '', password: '', role: 'agent' };
			createUserOpen = false;
			await loadCurrentView();
			notify('成员账号已创建');
		} catch (error) {
			formError = messageOf(error);
		} finally {
			busy = false;
		}
	}

	async function advanceStatus(ticket: Ticket) {
		if (!isStaff) return;
		const next: Status = ticket.status === 'open' ? 'in_progress'
			: ticket.status === 'in_progress' ? 'waiting'
			: ticket.status === 'waiting' ? 'resolved' : 'open';
		try {
			selectedTicket = await api<Ticket>(`/tickets/${ticket.id}/status`, {
				method: 'PATCH', body: JSON.stringify({ status: next })
			});
			await loadCurrentView();
			notify(`状态已更新为${statusLabel[next]}`);
		} catch (error) {
			pageError = messageOf(error);
		}
	}

	async function generateDraft(ticket: Ticket) {
		aiBusy = true;
		aiDraft = '';
		try {
			const result = await api<{ draft: string }>('/ai/draft', {
				method: 'POST',
				body: JSON.stringify({ title: ticket.title, description: ticket.description })
			});
			aiDraft = result.draft;
		} catch (error) {
			pageError = messageOf(error);
		} finally {
			aiBusy = false;
		}
	}

	function notify(text: string) {
		notice = text;
		window.setTimeout(() => notice = '', 3000);
	}

	function time(value: string) {
		if (!value) return '刚刚';
		return new Intl.DateTimeFormat('zh-CN', {
			month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', hour12: false
		}).format(new Date(value));
	}

	function dateToday() {
		return new Intl.DateTimeFormat('zh-CN', {
			month: 'long', day: 'numeric', weekday: 'long'
		}).format(new Date());
	}
</script>

<svelte:head>
	<title>{view === 'campus' ? '校园运行态势' : view === 'tickets' ? '工单工作台' : view === 'users' ? '成员管理' : '审计记录'} · 校务服务台</title>
</svelte:head>

{#if loading}
	<div class="boot-screen"><div class="brand-mark"><Headphones size={20} /></div><div class="boot-line"></div><p>正在连接服务台</p></div>
{:else if !user}
	<main class="login-shell">
		<section class="login-brand-panel">
			<div class="brand"><span class="brand-mark"><Headphones size={21} /></span><strong>校务服务台</strong></div>
			<div class="login-copy"><p class="eyebrow">CAMPUS SERVICE DESK</p><h1>让每个问题，<br />都有清晰的进度。</h1><p>校园 IT 支持与服务工单</p></div>
			<div class="login-foot"><span>信息技术服务中心</span><span>© 2026 校园服务平台</span></div>
		</section>
		<section class="login-main">
			<form class="login-form" onsubmit={login}>
				<div class="form-heading"><span class="section-kicker">账户访问</span><h2>登录工作台</h2><p>使用学校服务台账号继续</p></div>
				{#if pageError}<div class="notice error"><CircleAlert size={16} />{pageError}</div>{/if}
				<label><span>学校邮箱</span><input bind:value={loginEmail} type="email" autocomplete="username" placeholder="name@school.edu" required /></label>
				<label><span>密码</span><input bind:value={loginPassword} type="password" autocomplete="current-password" placeholder="输入密码" required /></label>
				<button class="button primary login-submit" type="submit" disabled={busy}>{#if busy}<span class="spinner"></span>{:else}登录 <ArrowUpRight size={16} />{/if}</button>
				<div class="login-security"><ShieldCheck size={15} />受保护的服务工作区</div>
			</form>
		</section>
	</main>
{:else}
	<div class="app-shell">
		{#if mobileNavOpen}<button class="mobile-scrim" aria-label="关闭导航" onclick={() => mobileNavOpen = false}></button>{/if}
		<aside class:mobile-open={mobileNavOpen} class="sidebar">
			<div class="sidebar-brand"><span class="brand-mark"><Headphones size={19} /></span><div><strong>校务服务台</strong><small>IT SERVICE DESK</small></div><button class="icon-button mobile-close" aria-label="关闭导航" onclick={() => mobileNavOpen = false}><X size={18} /></button></div>
			<p class="nav-caption">工作区</p>
			<nav class="nav-list" aria-label="主导航">
				{#if isStaff}
					<button class:active={view === 'campus'} onclick={() => void setView('campus')}><MapPinned size={18} /><span>校园运行态势</span><b>{activeCount + openCount}</b></button>
				{/if}
				<button class:active={view === 'tickets'} onclick={() => void setView('tickets')}><Inbox size={18} /><span>工单工作台</span><b>{openCount}</b></button>
				{#if isAdmin}
					<button class:active={view === 'users'} onclick={() => void setView('users')}><Users size={18} /><span>成员管理</span></button>
					<button class:active={view === 'audit'} onclick={() => void setView('audit')}><ShieldCheck size={18} /><span>审计记录</span></button>
				{/if}
			</nav>
			<div class="side-rule"></div>
			<p class="nav-caption">工单队列</p>
			<nav class="queue-list" aria-label="工单筛选">
				{#each statuses as item}
					<button class:queue-active={view === 'tickets' && statusFilter === item.id} onclick={() => { view = 'tickets'; statusFilter = item.id; selectedTicket = null; mobileNavOpen = false; void loadCurrentView(); }}>
						<span class:dot-all={item.id === 'all'} class:dot-open={item.id === 'open'} class:dot-progress={item.id === 'in_progress'} class:dot-waiting={item.id === 'waiting'} class:dot-resolved={item.id === 'resolved'} class="queue-dot"></span><span>{item.label}</span>
						<b>{item.id === 'all' ? tickets.length : tickets.filter((ticket) => ticket.status === item.id).length}</b>
					</button>
				{/each}
			</nav>
			<div class="sidebar-bottom">
				<div class="service-health"><span class="pulse"></span><span>服务运行正常</span><Activity size={15} /></div>
				<div class="user-card"><span class="avatar">{user.display_name.slice(0, 1)}</span><div class="user-meta"><strong>{user.display_name}</strong><small>{roleLabel[user.role]}</small></div><button class="icon-button" aria-label="退出登录" title="退出登录" onclick={() => void logout()}><LogOut size={17} /></button></div>
			</div>
		</aside>

		<div class="main-area">
			<header class="topbar">
				<div class="topbar-left"><button class="icon-button menu-button" aria-label="打开导航" onclick={() => mobileNavOpen = true}><span class="menu-glyph">☰</span></button><div class="breadcrumb"><span>服务工作区</span><i>/</i><strong>{view === 'campus' ? '校园运行态势' : view === 'tickets' ? '工单工作台' : view === 'users' ? '成员管理' : '审计记录'}</strong></div></div>
				<div class="topbar-right"><div class="date-stamp"><CalendarDays size={15} />{dateToday()}</div><span class="top-separator"></span><div class="top-user"><span class="avatar tiny">{user.display_name.slice(0, 1)}</span><span>{user.display_name}</span><ChevronDown size={14} /></div></div>
			</header>

			<main class="content-wrap">
				{#if pageError}<div class="notice error page-notice"><CircleAlert size={16} />{pageError}<button aria-label="关闭提示" onclick={() => pageError = ''}><X size={15} /></button></div>{/if}
				{#if notice}<div class="toast"><CircleCheck size={16} />{notice}</div>{/if}

				{#if view === 'campus'}
					<div class="page-heading campus-heading"><div><p class="eyebrow">CAMPUS OPERATIONS CENTER</p><h1>校园服务中控</h1><p class="page-subtitle">实时掌握服务请求、协同流转与运维处置。</p></div><div class="heading-actions"><span class="control-live"><i class="pulse"></i>实时数据</span><button class="button quiet" title="刷新工单" onclick={() => void loadCurrentView()}><RefreshCw size={16} /><span>刷新数据</span></button><button class="button primary" onclick={() => void setView('tickets')}><Inbox size={16} /><span>进入工单队列</span></button></div></div>
					<section class="metric-grid campus-metrics">
						<div class="metric"><div class="metric-top"><span>待处理</span><span class="metric-icon amber"><Inbox size={17} /></span></div><strong>{openCount}</strong><small>等待团队接手</small></div>
						<div class="metric"><div class="metric-top"><span>处理中</span><span class="metric-icon teal"><Wrench size={17} /></span></div><strong>{activeCount}</strong><small>正在跟进</small></div>
						<div class="metric"><div class="metric-top"><span>等待回复</span><span class="metric-icon blue"><Clock3 size={17} /></span></div><strong>{waitingCount}</strong><small>需要请求人补充信息</small></div>
						<div class="metric"><div class="metric-top"><span>紧急工单</span><span class="metric-icon red"><CircleAlert size={17} /></span></div><strong>{urgentCount}</strong><small>优先响应</small></div>
					</section>
					<ControlRoom {tickets} connected={eventsConnected} onOpenTicket={openControlTicket} />
				{:else if view === 'tickets'}
					<div class="page-heading"><div><p class="eyebrow">SERVICE OPERATIONS</p><h1>工单工作台</h1><p class="page-subtitle">集中处理校园服务请求，跟进每一个进度节点。</p></div><div class="heading-actions"><button class="button quiet" title="刷新工单" onclick={() => void loadCurrentView()}><RefreshCw size={16} /><span>刷新</span></button>{#if isStaff}<button class="button primary" onclick={() => { ticketForm.requester_name = user?.display_name || ''; ticketForm.requester_email = user?.email || ''; formError = ''; createTicketOpen = true; }}><Plus size={17} /><span>新建工单</span></button>{/if}</div></div>
					<section class="metric-grid">
						<div class="metric"><div class="metric-top"><span>待处理</span><span class="metric-icon amber"><Inbox size={17} /></span></div><strong>{openCount}</strong><small>等待团队接手</small></div>
						<div class="metric"><div class="metric-top"><span>处理中</span><span class="metric-icon teal"><Activity size={17} /></span></div><strong>{activeCount}</strong><small>正在跟进</small></div>
						<div class="metric"><div class="metric-top"><span>等待回复</span><span class="metric-icon blue"><Clock3 size={17} /></span></div><strong>{waitingCount}</strong><small>需要请求人补充信息</small></div>
						<div class="metric"><div class="metric-top"><span>紧急工单</span><span class="metric-icon red"><CircleAlert size={17} /></span></div><strong>{urgentCount}</strong><small>优先响应</small></div>
					</section>
					<section class="work-panel">
						<div class="panel-heading"><div><div class="panel-title"><h2>{statusFilter === 'all' ? '全部工单' : statuses.find((item) => item.id === statusFilter)?.label}</h2><span class="record-count">{shownTickets.length}</span></div><p>按最近更新排序</p></div><div class="list-tools"><label class="search-box"><Search size={16} /><input bind:value={search} placeholder="搜索工单、请求人" aria-label="搜索工单、请求人" /></label><label class="filter-select"><Filter size={15} /><select aria-label="筛选工单状态" bind:value={statusFilter}><option value="all">全部状态</option><option value="open">待处理</option><option value="in_progress">处理中</option><option value="waiting">等待回复</option><option value="resolved">已解决</option></select><ChevronDown size={14} /></label></div></div>
						<div class="table-scroll"><table class="ticket-table"><thead><tr><th>工单</th><th>请求人</th><th>分类</th><th>优先级</th><th>状态</th><th>更新时间</th><th></th></tr></thead><tbody>
							{#each shownTickets as ticket (ticket.id)}
								<tr class:row-selected={selectedTicket?.id === ticket.id} onclick={() => { selectedTicket = ticket; aiDraft = ''; }}>
									<td class="ticket-title"><span class="ticket-key">{ticket.ticket_key}</span><strong>{ticket.title}</strong></td>
									<td><strong class="requester">{ticket.requester_name}</strong><small class="subtext">{ticket.requester_email}</small></td><td><span class="category">{ticket.category}</span></td>
									<td><span class:urgent={ticket.priority === 'urgent'} class:high={ticket.priority === 'high'} class="priority"><i></i>{priorityLabel[ticket.priority]}</span></td>
									<td><span class:open={ticket.status === 'open'} class:progress={ticket.status === 'in_progress'} class:waiting={ticket.status === 'waiting'} class:resolved={ticket.status === 'resolved'} class="status">{statusLabel[ticket.status]}</span></td><td class="time-cell">{time(ticket.updated_at)}</td><td><ArrowUpRight size={16} class="row-arrow" /></td>
								</tr>
							{:else}
								<tr><td colspan="7"><div class="empty-state"><span class="empty-icon"><Inbox size={21} /></span><strong>{search ? '没有匹配的工单' : '当前队列暂无工单'}</strong><span>{search ? '试试其他关键词。' : '新请求会出现在这里。'}</span></div></td></tr>
							{/each}
						</tbody></table></div>
						<div class="table-footer"><span>显示 {shownTickets.length} 条记录</span><span><i class="pulse"></i> 实时更新已启用</span></div>
					</section>
					{#if selectedTicket}
						<div class="drawer-scrim" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) selectedTicket = null; }}>
							<aside class="drawer" aria-label="工单详情">
								<div class="drawer-head"><div><span class="ticket-key">{selectedTicket.ticket_key}</span><h2>{selectedTicket.title}</h2></div><button class="icon-button" aria-label="关闭详情" onclick={() => selectedTicket = null}><X size={18} /></button></div>
								<div class="drawer-pills"><span class:open={selectedTicket.status === 'open'} class:progress={selectedTicket.status === 'in_progress'} class:waiting={selectedTicket.status === 'waiting'} class:resolved={selectedTicket.status === 'resolved'} class="status">{statusLabel[selectedTicket.status]}</span><span class:urgent={selectedTicket.priority === 'urgent'} class:high={selectedTicket.priority === 'high'} class="priority"><i></i>{priorityLabel[selectedTicket.priority]}优先级</span></div>
								<section class="drawer-section"><span class="section-kicker">问题描述</span><p>{selectedTicket.description}</p></section>
								<section class="drawer-section"><span class="section-kicker">请求信息</span><div class="details"><div><small>请求人</small><strong>{selectedTicket.requester_name}</strong></div><div><small>联系邮箱</small><strong>{selectedTicket.requester_email}</strong></div><div><small>服务分类</small><strong>{selectedTicket.category}</strong></div><div><small>负责人</small><strong>{selectedTicket.assignee || '待分配'}</strong></div><div><small>创建时间</small><strong>{time(selectedTicket.created_at)}</strong></div><div><small>最后更新</small><strong>{time(selectedTicket.updated_at)}</strong></div></div></section>
								{#if isStaff}<section class="drawer-section ai-box"><div class="ai-title"><span><Sparkles size={15} /></span><div><strong>AI 处理建议</strong><small>服务端 AI 网关</small></div></div>{#if aiDraft}<p class="ai-draft">{aiDraft}</p>{/if}<button class="button quiet" disabled={aiBusy} onclick={() => void generateDraft(selectedTicket!)}><Sparkles size={15} />{aiBusy ? '正在生成…' : aiDraft ? '重新生成建议' : '生成处理建议'}</button></section>{/if}
								<div class="drawer-bottom">{#if isStaff}<button class="button primary full-width" onclick={() => void advanceStatus(selectedTicket!)}><Check size={16} />{selectedTicket.status === 'open' ? '开始处理' : selectedTicket.status === 'in_progress' ? '等待请求人回复' : selectedTicket.status === 'waiting' ? '标记为已解决' : '重新打开工单'}</button>{/if}<span><ShieldCheck size={14} />变更将记录在审计日志</span></div>
							</aside>
						</div>
					{/if}
				{:else if view === 'users'}
					<div class="page-heading"><div><p class="eyebrow">ACCESS CONTROL</p><h1>成员管理</h1><p class="page-subtitle">管理服务台账号与访问角色。</p></div><div class="heading-actions"><button class="button quiet" onclick={() => void loadCurrentView()}><RefreshCw size={16} />刷新</button><button class="button primary" onclick={() => { formError = ''; createUserOpen = true; }}><Plus size={17} />添加成员</button></div></div>
					<section class="work-panel"><div class="panel-heading"><div><div class="panel-title"><h2>服务台成员</h2><span class="record-count">{users.length}</span></div><p>角色权限由管理员维护</p></div></div><div class="table-scroll"><table class="ticket-table user-table"><thead><tr><th>成员</th><th>邮箱</th><th>角色</th><th>加入时间</th></tr></thead><tbody>{#each users as member (member.id)}<tr><td><strong>{member.display_name}</strong></td><td>{member.email}</td><td><span class="role-badge">{roleLabel[member.role]}</span></td><td class="time-cell">{time(member.created_at)}</td></tr>{:else}<tr><td colspan="4"><div class="empty-state"><span class="empty-icon"><Users size={21} /></span><strong>暂无成员</strong><span>添加需要访问服务台的团队成员。</span></div></td></tr>{/each}</tbody></table></div></section>
				{:else}
					<div class="page-heading"><div><p class="eyebrow">SECURITY &amp; COMPLIANCE</p><h1>审计记录</h1><p class="page-subtitle">查看账号、工单及权限的关键变更。</p></div><div class="heading-actions"><button class="button quiet" onclick={() => void loadCurrentView()}><RefreshCw size={16} />刷新</button></div></div>
					<section class="work-panel"><div class="panel-heading"><div><div class="panel-title"><h2>操作记录</h2><span class="record-count">{auditLogs.length}</span></div><p>最近 200 条记录</p></div></div><div class="table-scroll"><table class="ticket-table audit-table"><thead><tr><th>操作</th><th>执行人</th><th>资源</th><th>详情</th><th>时间</th></tr></thead><tbody>{#each auditLogs as log (log.id)}<tr><td><code>{log.action}</code></td><td>{log.actor_name || '系统'}</td><td>{log.resource_type}{log.resource_id ? ` · ${log.resource_id.slice(0, 8)}` : ''}</td><td class="audit-detail">{JSON.stringify(log.details)}</td><td class="time-cell">{time(log.created_at)}</td></tr>{:else}<tr><td colspan="5"><div class="empty-state"><span class="empty-icon"><ShieldCheck size={21} /></span><strong>暂无审计记录</strong><span>关键操作会显示在此处。</span></div></td></tr>{/each}</tbody></table></div></section>
				{/if}
				<footer class="page-footer"><span>校务服务台</span><span>校园 IT 服务与支持</span><span class="footer-secure">安全会话 <i class="pulse"></i></span></footer>
			</main>
		</div>
	</div>
{/if}

{#if createTicketOpen}
	<div class="modal-scrim" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) createTicketOpen = false; }}>
		<div class="modal" role="dialog" aria-modal="true" aria-labelledby="ticket-modal-title"><div class="modal-head"><div><span class="section-kicker">新请求</span><h2 id="ticket-modal-title">创建工单</h2></div><button class="icon-button" aria-label="关闭" onclick={() => createTicketOpen = false}><X size={18} /></button></div>
			<form class="modal-form" onsubmit={submitTicket}>
				<label><span>问题标题</span><input bind:value={ticketForm.title} maxlength="180" placeholder="用一句话说明遇到的问题" required /></label>
				<div class="form-row"><label><span>服务分类</span><select bind:value={ticketForm.category}>{#each categories as category}<option value={category}>{category}</option>{/each}</select></label><label><span>优先级</span><select bind:value={ticketForm.priority}><option value="low">低</option><option value="normal">普通</option><option value="high">高</option><option value="urgent">紧急</option></select></label></div>
				<label><span>问题描述</span><textarea bind:value={ticketForm.description} rows="4" maxlength="8000" placeholder="补充影响范围、设备信息或已尝试的步骤" required></textarea></label>
				<div class="form-row"><label><span>请求人</span><input bind:value={ticketForm.requester_name} maxlength="120" required /></label><label><span>联系邮箱</span><input bind:value={ticketForm.requester_email} type="email" required /></label></div>
				{#if formError}<div class="notice error"><CircleAlert size={16} />{formError}</div>{/if}
				<div class="modal-actions"><button class="button quiet" type="button" onclick={() => createTicketOpen = false}>取消</button><button class="button primary" type="submit" disabled={busy}>{#if busy}<span class="spinner"></span>{:else}<Plus size={16} />创建工单{/if}</button></div>
			</form>
		</div>
	</div>
{/if}

{#if createUserOpen}
	<div class="modal-scrim" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) createUserOpen = false; }}>
		<div class="modal compact-modal" role="dialog" aria-modal="true" aria-labelledby="user-modal-title"><div class="modal-head"><div><span class="section-kicker">访问控制</span><h2 id="user-modal-title">添加成员</h2></div><button class="icon-button" aria-label="关闭" onclick={() => createUserOpen = false}><X size={18} /></button></div>
			<form class="modal-form" onsubmit={submitUser}>
				<label><span>姓名</span><input bind:value={userForm.display_name} maxlength="120" required /></label>
				<label><span>学校邮箱</span><input bind:value={userForm.email} type="email" required /></label>
				<label><span>初始密码</span><input bind:value={userForm.password} type="password" minlength="12" autocomplete="new-password" required /><small class="field-hint">至少 12 位，请通过安全渠道告知本人。</small></label>
				<label><span>访问角色</span><select bind:value={userForm.role}><option value="agent">处理人员</option><option value="viewer">只读成员</option><option value="admin">管理员</option></select></label>
				{#if formError}<div class="notice error"><CircleAlert size={16} />{formError}</div>{/if}
				<div class="modal-actions"><button class="button quiet" type="button" onclick={() => createUserOpen = false}>取消</button><button class="button primary" type="submit" disabled={busy}>{#if busy}<span class="spinner"></span>{:else}<Plus size={16} />创建账号{/if}</button></div>
			</form>
		</div>
	</div>
{/if}
