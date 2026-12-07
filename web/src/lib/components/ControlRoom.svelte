<script lang="ts">
	import {
		Activity, ArrowRight, ArrowUpRight, Boxes, CircleDot, Clock3, Radio,
		ShieldCheck, Signal, TicketCheck, Users, Wrench
	} from 'lucide-svelte';

	type Status = 'open' | 'in_progress' | 'waiting' | 'resolved';
	type Ticket = {
		id: string; ticket_key: string; title: string; description: string;
		requester_name: string; requester_email: string; assignee: string | null;
		category: string; status: Status; priority: 'low' | 'normal' | 'high' | 'urgent';
		created_at: string; updated_at: string;
	};

	let {
		tickets,
		connected,
		onOpenTicket
	}: {
		tickets: Ticket[];
		connected: boolean;
		onOpenTicket: (ticket?: Ticket, category?: string, status?: Status | 'all') => void;
	} = $props();

	const statusLabels: Record<Status, string> = {
		open: '待处理',
		in_progress: '处理中',
		waiting: '等待回复',
		resolved: '已解决'
	};
	const statusStyles: Record<Status, string> = {
		open: 'amber',
		in_progress: 'teal',
		waiting: 'blue',
		resolved: 'muted'
	};

	const latestTickets = $derived(
		[...tickets].sort((a, b) => Date.parse(b.updated_at) - Date.parse(a.updated_at)).slice(0, 4)
	);
	const categoryLoads = $derived(
		[...new Set(tickets.map((ticket) => ticket.category))]
			.map((category) => ({
				category,
				count: tickets.filter((ticket) => ticket.category === category).length
			}))
			.sort((a, b) => b.count - a.count)
			.slice(0, 5)
	);
	const maxCategoryLoad = $derived(Math.max(1, ...categoryLoads.map((item) => item.count)));
	const workflow = $derived(
		(['open', 'in_progress', 'waiting', 'resolved'] as Status[]).map((status) => ({
			status,
			count: tickets.filter((ticket) => ticket.status === status).length
		}))
	);

	function updated(value: string) {
		if (!value) return '刚刚';
		return new Intl.DateTimeFormat('zh-CN', {
			hour: '2-digit', minute: '2-digit', hour12: false
		}).format(new Date(value));
	}
</script>

<section class="control-room" aria-label="校园服务中控">
	<section class="control-board" aria-label="校园服务流转中控图">
		<header class="board-header">
			<div class="board-title">
				<span class="board-mark"><Activity size={17} /></span>
				<div>
					<p>OPERATIONS CONTROL</p>
					<h2>服务流转总线</h2>
				</div>
			</div>
			<div class="board-state">
				<span class:offline={!connected} class="connection-state"><i></i>{connected ? '数据链路已连接' : '等待数据链路'}</span>
				<span class="board-divider"></span>
				<span class="board-period"><Radio size={14} />实时视图</span>
			</div>
		</header>

		<div class="board-content">
			<div class="flow-panel">
				<div class="flow-panel-top">
					<div><span class="flow-caption">SERVICE NETWORK</span><span class="flow-secondary">业务流向示意</span></div>
					<span class="flow-online"><Signal size={13} />{tickets.length} 条工单数据</span>
				</div>

				<div class="flow-stage">
					<svg class="flow-lines" viewBox="0 0 760 300" preserveAspectRatio="none" aria-hidden="true">
						<path class="flow-base" d="M110 78 C226 78 258 143 365 150" />
						<path class="flow-pulse cyan" d="M110 78 C226 78 258 143 365 150" />
						<path class="flow-base" d="M110 222 C226 222 258 157 365 150" />
						<path class="flow-pulse mint" d="M365 150 C472 143 510 78 650 78" />
						<path class="flow-base" d="M365 150 C472 157 510 222 650 222" />
						<path class="flow-pulse amber" d="M650 222 C510 222 472 157 365 150" />
					</svg>

					<div class="flow-nodes">
						<button class="flow-node source-node source-top" onclick={() => onOpenTicket()}>
							<span class="node-icon people"><Users size={17} /></span>
							<span class="node-copy"><strong>师生报事</strong><small>服务请求入口</small></span>
							<ArrowUpRight size={13} class="node-arrow" />
						</button>
						<button class="flow-node source-node source-bottom" onclick={() => onOpenTicket()}>
							<span class="node-icon collab"><Boxes size={17} /></span>
							<span class="node-copy"><strong>部门协同</strong><small>教学与办公保障</small></span>
							<ArrowUpRight size={13} class="node-arrow" />
						</button>

						<button class="flow-node service-core" onclick={() => onOpenTicket()}>
							<span class="core-signal"><CircleDot size={19} /></span>
							<span class="core-copy"><strong>服务调度</strong><small>统一工单中枢</small></span>
							<span class="core-count"><b>{tickets.length}</b><small>条记录</small></span>
						</button>

						<button class="flow-node execution-node execution-top" onclick={() => onOpenTicket(undefined, undefined, 'open')}>
							<span class="node-icon triage"><Signal size={16} /></span>
							<span class="node-copy"><strong>智能分派</strong><small>{tickets.filter((ticket) => ticket.status === 'open').length} 条待接手</small></span>
							<ArrowRight size={13} class="node-arrow" />
						</button>
						<button class="flow-node execution-node execution-bottom" onclick={() => onOpenTicket(undefined, undefined, 'in_progress')}>
							<span class="node-icon repair"><Wrench size={16} /></span>
							<span class="node-copy"><strong>运维执行</strong><small>{tickets.filter((ticket) => ticket.status === 'in_progress').length} 条处理中</small></span>
							<ArrowRight size={13} class="node-arrow" />
						</button>
					</div>
				</div>

				<div class="flow-legend">
					<span><i class="legend-dot inbound"></i>请求汇入</span>
					<span><i class="legend-dot dispatch"></i>处置流转</span>
					<span class="legend-note"><ShieldCheck size={13} />状态变更需授权确认</span>
				</div>
			</div>

			<aside class="activity-panel" aria-label="最近更新工单">
				<div class="activity-heading">
					<div><span class="flow-caption">LIVE QUEUE</span><h3>最新工单动态</h3></div>
					<button aria-label="查看全部工单" title="查看全部工单" onclick={() => onOpenTicket()}><ArrowUpRight size={15} /></button>
				</div>
				<div class="activity-list">
					{#each latestTickets as ticket (ticket.id)}
						<button class="activity-item" onclick={() => onOpenTicket(ticket)}>
							<span class:urgent={ticket.priority === 'urgent'} class:priority-mark={true}></span>
							<span class="activity-copy">
								<span class="activity-meta"><b>{ticket.ticket_key}</b><time>{updated(ticket.updated_at)}</time></span>
								<strong>{ticket.title}</strong>
								<span class="activity-foot"><span>{ticket.category}</span><span class:amber={ticket.status === 'open'} class:teal={ticket.status === 'in_progress'} class:blue={ticket.status === 'waiting'} class:muted={ticket.status === 'resolved'} class="mini-status">{statusLabels[ticket.status]}</span></span>
							</span>
						</button>
					{:else}
						<div class="activity-empty"><TicketCheck size={22} /><strong>暂无工单动态</strong><span>新服务请求会显示在这里</span></div>
					{/each}
				</div>
				<button class="all-tickets" onclick={() => onOpenTicket()}>打开工单队列 <ArrowRight size={14} /></button>
			</aside>
		</div>
	</section>

	<section class="insight-grid" aria-label="工单统计分析">
		<div class="insight-section">
			<div class="insight-heading"><div><span class="flow-caption">REQUEST MIX</span><h3>服务分类负载</h3></div><span class="insight-total">{tickets.length} 条</span></div>
			<div class="category-list">
				{#each categoryLoads as item (item.category)}
					<button class="category-row" onclick={() => onOpenTicket(undefined, item.category)}>
						<span class="category-name">{item.category}</span>
						<span class="category-track"><i style={`--load: ${Math.max(5, item.count / maxCategoryLoad * 100)}%`}></i></span>
						<b>{item.count}</b>
					</button>
				{:else}
					<p class="insight-empty">暂无分类数据</p>
				{/each}
			</div>
		</div>

		<div class="insight-section workflow-section">
			<div class="insight-heading"><div><h3>工单处理分布</h3></div><span class="insight-total"><i class="pulse"></i>同步中</span></div>
			<div class="workflow-list">
				{#each workflow as item (item.status)}
					<button class="workflow-row" onclick={() => onOpenTicket(undefined, undefined, item.status)}>
						<span class={`workflow-dot ${statusStyles[item.status]}`}></span>
						<span class="workflow-label">{statusLabels[item.status]}</span>
						<span class="workflow-track"><i class={statusStyles[item.status]} style={`--load: ${tickets.length ? Math.max(2, item.count / tickets.length * 100) : 0}%`}></i></span>
						<b>{item.count}</b>
					</button>
				{/each}
			</div>
		</div>
	</section>
</section>

<style>
	:global(.control-live) { display: inline-flex; align-items: center; gap: 8px; min-height: 34px; padding: 0 10px; border: 1px solid #dfe8e4; border-radius: 4px; color: #56736c; background: #fff; font-size: 10px; }
	.control-room { display: grid; gap: 17px; min-width: 0; }
	.control-board { overflow: hidden; border: 1px solid #1b2c31; border-radius: 7px; color: #e7f0ef; background: #101b20; box-shadow: 0 12px 28px #132b3212; }
	.board-header { display: flex; align-items: center; justify-content: space-between; min-height: 63px; padding: 0 20px; border-bottom: 1px solid #ffffff12; }
	.board-title, .board-state, .board-period, .connection-state { display: flex; align-items: center; }
	.board-title { gap: 11px; }
	.board-mark { display: grid; place-items: center; width: 32px; height: 32px; border: 1px solid #36c1a52c; border-radius: 5px; color: #56d6ba; background: #1a554b40; }
	.board-title p, .flow-caption { margin: 0; color: #73888b; font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 9px; font-weight: 600; }
	.board-title h2 { margin: 3px 0 0; color: #eff7f5; font-size: 13px; font-weight: 600; }
	.board-state { gap: 13px; color: #89a09f; font-size: 10px; }
	.connection-state { gap: 7px; color: #8fb5a8; }
	.connection-state i { width: 6px; height: 6px; border-radius: 50%; background: #63d6a6; box-shadow: 0 0 0 3px #63d6a61c; }
	.connection-state.offline i { background: #d89859; box-shadow: 0 0 0 3px #d898591c; }
	.board-divider { width: 1px; height: 17px; background: #ffffff20; }
	.board-period { gap: 6px; }
	.board-content { display: grid; grid-template-columns: minmax(0, 1.55fr) minmax(258px, .78fr); min-height: 340px; }
	.flow-panel { min-width: 0; padding: 18px 20px 13px; }
	.flow-panel-top, .activity-heading, .insight-heading { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
	.flow-panel-top > div { display: flex; align-items: baseline; gap: 10px; }
	.flow-secondary { color: #91a3a4; font-size: 10px; }
	.flow-online { display: inline-flex; align-items: center; gap: 6px; color: #82999a; font-size: 9px; white-space: nowrap; }
	.flow-online svg { color: #55c8b0; }
	.flow-stage { position: relative; height: 264px; margin-top: 8px; background-image: linear-gradient(#78909612 1px, transparent 1px), linear-gradient(90deg, #78909612 1px, transparent 1px); background-size: 28px 28px; }
	.flow-stage::before { position: absolute; inset: 0; border: 1px solid #8aa5a40d; content: ''; pointer-events: none; }
	.flow-lines { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
	.flow-base, .flow-pulse { fill: none; stroke-width: 1.5; }
	.flow-base { stroke: #7f999b32; stroke-dasharray: 2 6; }
	.flow-pulse { stroke-dasharray: 2 11; stroke-linecap: round; animation: signal-flow 1.25s linear infinite; }
	.flow-pulse.cyan { stroke: #53c6d0; }
	.flow-pulse.mint { stroke: #56d7a7; animation-direction: reverse; }
	.flow-pulse.amber { stroke: #dcad5a; }
	@keyframes signal-flow { to { stroke-dashoffset: -26; } }
	.flow-nodes { position: absolute; inset: 0; display: grid; grid-template-columns: minmax(108px, 1fr) minmax(145px, 1.2fr) minmax(108px, 1fr); grid-template-rows: 1fr 1fr; align-items: center; justify-items: center; padding: 6px 1px; }
	.flow-node { position: relative; z-index: 1; display: flex; align-items: center; min-width: 0; border: 1px solid #385056; border-radius: 5px; color: #dce8e6; background: #142328; box-shadow: 0 8px 22px #07111550; text-align: left; cursor: pointer; transition: border-color .16s, transform .16s, background .16s; }
	.flow-node:hover { transform: translateY(-2px); border-color: #5d8f86; background: #1a3034; }
	.source-node, .execution-node { width: min(100%, 145px); min-height: 55px; gap: 8px; padding: 8px; }
	.source-top, .execution-top { grid-row: 1; }
	.source-bottom, .execution-bottom { grid-row: 2; }
	.source-node { grid-column: 1; }
	.service-core { grid-column: 2; grid-row: 1 / span 2; display: grid; justify-items: center; gap: 7px; width: 130px; min-height: 138px; padding: 15px 10px 11px; border-color: #36766d; background: #17302f; text-align: center; box-shadow: 0 0 0 5px #40c7a50d, 0 0 0 12px #40c7a508, 0 12px 28px #060e1166; }
	.service-core::before { position: absolute; inset: -8px; border: 1px solid #51c6a526; border-radius: 9px; content: ''; pointer-events: none; }
	.core-signal { display: grid; place-items: center; width: 36px; height: 36px; border: 1px solid #51c6a544; border-radius: 7px; color: #78e2c3; background: #20534a; }
	.core-copy { display: grid; gap: 2px; }
	.core-copy strong { color: #f1f8f5; font-size: 11px; }
	.core-copy small, .core-count small { color: #91afaa; font-size: 8px; }
	.core-count { display: flex; align-items: baseline; gap: 5px; padding-top: 6px; border-top: 1px solid #ffffff18; }
	.core-count b { color: #d9f5e9; font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 14px; font-weight: 600; }
	.execution-node { grid-column: 3; }
	.node-icon { display: grid; place-items: center; flex: 0 0 27px; width: 27px; height: 27px; border-radius: 4px; }
	.node-icon.people { color: #79d8d7; background: #2e73714a; }
	.node-icon.collab { color: #b5a3ea; background: #6151854a; }
	.node-icon.triage { color: #e2c078; background: #7c633b4a; }
	.node-icon.repair { color: #77d8a8; background: #3577594a; }
	.node-copy { display: grid; min-width: 0; flex: 1; gap: 4px; }
	.node-copy strong { overflow: hidden; color: #e0eae8; font-size: 9px; font-weight: 600; text-overflow: ellipsis; white-space: nowrap; }
	.node-copy small { overflow: hidden; color: #84999a; font-size: 8px; text-overflow: ellipsis; white-space: nowrap; }
	.node-arrow { flex: 0 0 auto; color: #68817f; }
	.flow-legend { display: flex; align-items: center; gap: 17px; min-height: 23px; color: #86999b; font-size: 8px; }
	.flow-legend > span { display: inline-flex; align-items: center; gap: 6px; }
	.legend-dot { width: 6px; height: 6px; border-radius: 50%; }
	.legend-dot.inbound { background: #53c6d0; }
	.legend-dot.dispatch { background: #dcad5a; }
	.legend-note { margin-left: auto; color: #6f8687; }
	.activity-panel { display: flex; min-width: 0; flex-direction: column; padding: 20px 17px 13px; border-left: 1px solid #ffffff13; background: #142126; }
	.activity-heading { align-items: flex-start; margin-bottom: 10px; }
	.activity-heading h3, .insight-heading h3 { margin: 4px 0 0; color: #edf4f1; font-size: 12px; font-weight: 600; }
	.activity-heading > button { display: grid; place-items: center; width: 27px; height: 27px; border: 1px solid #ffffff17; border-radius: 4px; color: #91aaa5; background: transparent; cursor: pointer; }
	.activity-heading > button:hover { color: #fff; border-color: #58b9a2; }
	.activity-list { display: grid; }
	.activity-item { display: flex; align-items: flex-start; gap: 10px; width: 100%; min-height: 62px; padding: 10px 0; border: 0; border-top: 1px solid #ffffff11; color: inherit; background: transparent; text-align: left; cursor: pointer; }
	.activity-item:hover .activity-copy > strong { color: #8ee0c5; }
	.priority-mark { flex: 0 0 7px; width: 7px; height: 7px; margin-top: 5px; border-radius: 50%; background: #91a3a0; }
	.priority-mark.urgent { background: #f0786d; box-shadow: 0 0 0 3px #f0786d1d; }
	.activity-copy { display: grid; min-width: 0; flex: 1; gap: 5px; }
	.activity-meta, .activity-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
	.activity-meta b { color: #80a09a; font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 8px; font-weight: 500; }
	.activity-meta time { color: #73888a; font-size: 8px; }
	.activity-copy > strong { overflow: hidden; color: #dce7e4; font-size: 9px; font-weight: 500; text-overflow: ellipsis; white-space: nowrap; transition: color .12s; }
	.activity-foot > span:first-child { overflow: hidden; color: #819393; font-size: 8px; text-overflow: ellipsis; white-space: nowrap; }
	.mini-status { flex: 0 0 auto; font-size: 8px; }
	.mini-status.amber { color: #e8bd6b; }
	.mini-status.teal { color: #72d1b2; }
	.mini-status.blue { color: #83b8e1; }
	.mini-status.muted { color: #93a09e; }
	.activity-empty { display: grid; justify-items: center; gap: 6px; padding: 27px 5px; color: #718889; text-align: center; }
	.activity-empty svg { color: #56b39d; }
	.activity-empty strong { color: #b6c6c3; font-size: 9px; }
	.activity-empty span { font-size: 8px; }
	.all-tickets { display: flex; align-items: center; justify-content: space-between; width: 100%; min-height: 32px; margin-top: auto; padding: 8px 0 0; border: 0; border-top: 1px solid #ffffff14; color: #8fcdb8; background: transparent; font-size: 9px; cursor: pointer; }
	.all-tickets:hover { color: #d5f1e5; }
	.insight-grid { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 27px; padding: 2px 3px 15px; }
	.insight-section { min-width: 0; padding: 3px 0 0; }
	.workflow-section { padding-left: 27px; border-left: 1px solid #e2e9e7; }
	.insight-heading { margin-bottom: 12px; }
	.insight-heading h3 { color: #2c4248; }
	.insight-total { display: inline-flex; align-items: center; gap: 7px; color: #859293; font-size: 9px; }
	.insight-total .pulse { width: 6px; height: 6px; }
	.category-list, .workflow-list { display: grid; gap: 3px; }
	.category-row, .workflow-row { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 25px; padding: 3px 1px; border: 0; color: #65777a; background: transparent; text-align: left; cursor: pointer; }
	.category-row:hover .category-name, .workflow-row:hover .workflow-label { color: #147f70; }
	.category-name { flex: 0 1 105px; overflow: hidden; font-size: 9px; text-overflow: ellipsis; white-space: nowrap; }
	.category-track, .workflow-track { position: relative; display: block; flex: 1; height: 4px; overflow: hidden; border-radius: 4px; background: #e8eeeb; }
	.category-track i, .workflow-track i { display: block; width: var(--load); height: 100%; border-radius: inherit; background: #38a994; transition: width .3s; }
	.category-track i { background: linear-gradient(90deg, #4db8a4, #81c995); }
	.category-row b, .workflow-row b { min-width: 20px; color: #334b50; font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 9px; font-weight: 600; text-align: right; }
	.workflow-row { gap: 9px; }
	.workflow-dot { flex: 0 0 6px; width: 6px; height: 6px; border-radius: 50%; }
	.workflow-dot.amber { background: #d99b37; }
	.workflow-dot.teal { background: #24a58d; }
	.workflow-dot.blue { background: #5c91c3; }
	.workflow-dot.muted { background: #a3afab; }
	.workflow-label { flex: 0 0 52px; color: #65777a; font-size: 9px; }
	.workflow-track i.amber { background: #d99b37; }
	.workflow-track i.teal { background: #24a58d; }
	.workflow-track i.blue { background: #5c91c3; }
	.workflow-track i.muted { background: #a3afab; }
	.insight-empty { margin: 8px 0; color: #8b9898; font-size: 9px; }

	@media (max-width: 1180px) {
		.board-content { grid-template-columns: minmax(0, 1.35fr) minmax(235px, .8fr); }
		.flow-panel { padding-right: 14px; padding-left: 14px; }
		.activity-panel { padding-right: 13px; padding-left: 13px; }
		.flow-nodes { grid-template-columns: minmax(92px, 1fr) minmax(132px, 1.15fr) minmax(92px, 1fr); }
		.source-node, .execution-node { gap: 6px; padding: 7px; }
	}
	@media (max-width: 900px) {
		.board-content { grid-template-columns: 1fr; }
		.activity-panel { border-top: 1px solid #ffffff13; border-left: 0; }
		.activity-list { grid-template-columns: repeat(2, minmax(0, 1fr)); column-gap: 18px; }
		.all-tickets { margin-top: 8px; }
	}
	@media (max-width: 620px) {
		.control-room { gap: 13px; }
		.board-header { align-items: flex-start; flex-direction: column; gap: 9px; padding: 13px 14px; }
		.board-state { width: 100%; justify-content: space-between; }
		.flow-panel { padding: 14px 10px 10px; }
		.flow-panel-top { padding: 0 2px; }
		.flow-panel-top > div { gap: 7px; }
		.flow-secondary, .flow-online { font-size: 8px; }
		.flow-stage { height: 246px; margin-top: 10px; background-size: 24px 24px; }
		.flow-nodes { grid-template-columns: minmax(82px, 1fr) minmax(112px, 1.15fr) minmax(82px, 1fr); padding-right: 0; padding-left: 0; }
		.source-node, .execution-node { width: 100%; min-height: 49px; gap: 5px; padding: 5px; }
		.node-icon { flex-basis: 22px; width: 22px; height: 22px; }
		.node-icon svg { width: 14px; height: 14px; }
		.node-copy strong { font-size: 8px; }
		.node-copy small { font-size: 7px; }
		.node-arrow { width: 11px; }
		.service-core { width: 102px; min-height: 125px; padding: 11px 6px 9px; }
		.core-copy strong { font-size: 10px; }
		.flow-legend { flex-wrap: wrap; gap: 9px 12px; padding: 0 2px; }
		.legend-note { margin-left: 0; }
		.activity-panel { padding: 14px 13px 11px; }
		.activity-list { grid-template-columns: 1fr; }
		.insight-grid { grid-template-columns: 1fr; gap: 16px; padding-right: 2px; padding-left: 2px; }
		.workflow-section { padding-top: 15px; padding-left: 0; border-top: 1px solid #e2e9e7; border-left: 0; }
		.category-name { flex-basis: 95px; }
	}
	@media (prefers-reduced-motion: reduce) {
		.flow-pulse { animation: none; }
		.flow-node, .category-track i, .workflow-track i { transition: none; }
	}
</style>
