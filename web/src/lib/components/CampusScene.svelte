<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Activity, ArrowDownLeft, ArrowUpRight, Building2, LocateFixed, Map as MapIcon, Radio,
		TicketCheck, Waves
	} from 'lucide-svelte';

	type Ticket = {
		id: string;
		ticket_key: string;
		title: string;
		description: string;
		requester_name: string;
		requester_email: string;
		assignee: string | null;
		category: string;
		status: 'open' | 'in_progress' | 'waiting' | 'resolved';
		priority: 'low' | 'normal' | 'high' | 'urgent';
		created_at: string;
		updated_at: string;
	};

	type Building = {
		id: string;
		name: string;
		kind: 'dorm' | 'academic' | 'service' | 'dining' | 'culture';
		x: number;
		z: number;
		width: number;
		depth: number;
		height: number;
		aliases: string[];
	};

	type SceneHandle = { dispose: () => void; resetView: () => void };

	let { tickets = [] }: { tickets?: Ticket[] } = $props();
	let canvasWrap: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let selectedBuilding = $state<Building | null>(null);
	let sceneReady = $state(false);
	let sceneError = $state('');
	let sceneHandle: SceneHandle | null = null;

	const statusText: Record<Ticket['status'], string> = {
		open: '待处理',
		in_progress: '处理中',
		waiting: '待回复',
		resolved: '已解决'
	};

	const buildings: Building[] = [
		{ id: 'dorm-1', name: '雅苑公寓 1', kind: 'dorm', x: -34, z: -13, width: 7.5, depth: 5.5, height: 5.6, aliases: ['雅苑公寓1', '雅苑1'] },
		{ id: 'dorm-2', name: '雅苑公寓 2', kind: 'dorm', x: -24, z: -13, width: 7.5, depth: 5.5, height: 5, aliases: ['雅苑公寓2', '雅苑2'] },
		{ id: 'dorm-3', name: '雅苑公寓 3', kind: 'dorm', x: -34, z: -5, width: 7.5, depth: 5.5, height: 4.5, aliases: ['雅苑公寓3', '雅苑3'] },
		{ id: 'dorm-4', name: '雅苑公寓 4', kind: 'dorm', x: -24, z: -5, width: 7.5, depth: 5.5, height: 5.3, aliases: ['雅苑公寓4', '雅苑4'] },
		{ id: 'dorm-5', name: '雅苑公寓 5', kind: 'dorm', x: -34, z: 3, width: 7.5, depth: 5.5, height: 4.7, aliases: ['雅苑公寓5', '雅苑5'] },
		{ id: 'dorm-6', name: '雅苑公寓 6', kind: 'dorm', x: -24, z: 3, width: 7.5, depth: 5.5, height: 5.4, aliases: ['雅苑公寓6', '雅苑6'] },
		{ id: 'east-dorm-1', name: '和苑 1', kind: 'dorm', x: 40, z: -14, width: 7, depth: 5.2, height: 4.7, aliases: ['和苑1'] },
		{ id: 'east-dorm-2', name: '和苑 2', kind: 'dorm', x: 40, z: -6, width: 7, depth: 5.2, height: 5.4, aliases: ['和苑2'] },
		{ id: 'east-dorm-3', name: '和苑 3', kind: 'dorm', x: 40, z: 2, width: 7, depth: 5.2, height: 5, aliases: ['和苑3'] },
		{ id: 'east-dorm-4', name: '和苑 4', kind: 'dorm', x: 40, z: 10, width: 7, depth: 5.2, height: 5.8, aliases: ['和苑4'] },
		{ id: 'library', name: '图书馆', kind: 'academic', x: -6, z: 8, width: 12, depth: 8, height: 7.3, aliases: ['图书馆'] },
		{ id: 'hanhua', name: '翰华楼', kind: 'academic', x: 6, z: 9, width: 8, depth: 6, height: 5.4, aliases: ['翰华楼'] },
		{ id: 'xingzhi-a', name: '行知楼 A', kind: 'academic', x: 8, z: 18, width: 8, depth: 5.5, height: 4.8, aliases: ['行知楼a', '行知楼A'] },
		{ id: 'xingzhi-b', name: '行知楼 B', kind: 'academic', x: 8, z: 25, width: 8, depth: 5.5, height: 5.4, aliases: ['行知楼b', '行知楼B'] },
		{ id: 'lide-a', name: '立德楼 A', kind: 'academic', x: 21, z: 18, width: 8.5, depth: 6, height: 5.3, aliases: ['立德楼a', '立德楼A'] },
		{ id: 'lide-b', name: '立德楼 B', kind: 'academic', x: 33, z: 18, width: 8, depth: 5.5, height: 5.8, aliases: ['立德楼b', '立德楼B'] },
		{ id: 'lide-c', name: '立德楼 C', kind: 'academic', x: 21, z: 26, width: 8, depth: 5.5, height: 6.2, aliases: ['立德楼c', '立德楼C'] },
		{ id: 'lide-d', name: '立德楼 D', kind: 'academic', x: 33, z: 26, width: 8, depth: 5.5, height: 5.5, aliases: ['立德楼d', '立德楼D'] },
		{ id: 'lide-e', name: '立德楼 E', kind: 'academic', x: 27, z: 34, width: 9, depth: 5.5, height: 4.8, aliases: ['立德楼e', '立德楼E'] },
		{ id: 'qixian', name: '齐贤楼', kind: 'academic', x: 24, z: -24, width: 10, depth: 6.5, height: 6.6, aliases: ['齐贤楼'] },
		{ id: 'deji', name: '德技楼', kind: 'academic', x: 32, z: -15, width: 11, depth: 7.5, height: 6.8, aliases: ['德技楼'] },
		{ id: 'training-a', name: '强技楼 A', kind: 'academic', x: 10, z: 39, width: 8, depth: 6, height: 4.8, aliases: ['强技楼a', '强技楼A'] },
		{ id: 'training-b', name: '强技楼 B', kind: 'academic', x: 10, z: 32, width: 8, depth: 5.5, height: 4.3, aliases: ['强技楼b', '强技楼B'] },
		{ id: 'service-center', name: '服务中心', kind: 'service', x: -34, z: 35, width: 8, depth: 6, height: 3.8, aliases: ['服务中心'] },
		{ id: 'canteen-west', name: '沁华餐厅', kind: 'dining', x: -45, z: 17, width: 8, depth: 6, height: 3.5, aliases: ['沁华餐厅', '沁华食堂'] },
		{ id: 'canteen-east', name: '芳华餐厅', kind: 'dining', x: 31, z: -4, width: 8, depth: 6, height: 3.7, aliases: ['芳华餐厅'] },
		{ id: 'museum', name: '暖通博物馆', kind: 'culture', x: 18, z: -16, width: 8, depth: 6, height: 4.3, aliases: ['暖通博物馆'] },
		{ id: 'park-history', name: '党史教育基地', kind: 'culture', x: -3, z: -26, width: 5, depth: 4, height: 2.7, aliases: ['党史教育基地'] }
	];

	const selectedTickets = $derived.by(() => {
		if (!selectedBuilding) return [];
		const searchable = [selectedBuilding.name, ...selectedBuilding.aliases]
			.map((value) => value.toLocaleLowerCase().replace(/\s/g, ''));
		return tickets.filter((ticket) => {
			const text = `${ticket.title} ${ticket.description}`.toLocaleLowerCase().replace(/\s/g, '');
			return searchable.some((alias) => alias && text.includes(alias));
		});
	});

	const newestTickets = $derived(
		[...tickets].sort((a, b) => new Date(b.updated_at).getTime() - new Date(a.updated_at).getTime()).slice(0, 4)
	);

	onMount(() => {
		let cancelled = false;
		void createScene().then((handle) => {
			if (cancelled) {
				handle.dispose();
				return;
			}
			sceneHandle = handle;
			sceneReady = true;
		}).catch(() => {
			sceneError = '三维场景暂时无法启动，请检查浏览器的 WebGL 支持。';
		});
		return () => {
			cancelled = true;
			sceneHandle?.dispose();
		};
	});

	function resetView() {
		sceneHandle?.resetView();
	}

	async function createScene(): Promise<SceneHandle> {
		const THREE = await import('three');
		const { OrbitControls } = await import('three/addons/controls/OrbitControls.js');
		const scene = new THREE.Scene();
		scene.background = new THREE.Color('#eaf1e9');
		scene.fog = new THREE.Fog('#eaf1e9', 150, 270);

		const camera = new THREE.OrthographicCamera(-73, 73, 54, -54, 0.1, 450);
		const initialPosition = new THREE.Vector3(103, 118, 125);
		camera.position.copy(initialPosition);
		camera.lookAt(0, 0, 0);
		camera.zoom = 1.04;

		const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: false });
		renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.75));
		renderer.setSize(canvasWrap.clientWidth, canvasWrap.clientHeight, false);
		renderer.shadowMap.enabled = true;
		renderer.shadowMap.type = THREE.PCFSoftShadowMap;
		renderer.outputColorSpace = THREE.SRGBColorSpace;
		renderer.toneMapping = THREE.ACESFilmicToneMapping;
		renderer.toneMappingExposure = 0.98;

		const controls = new OrbitControls(camera, canvas);
		const target = new THREE.Vector3(0, 1, 0);
		controls.target.copy(target);
		controls.enableDamping = true;
		controls.dampingFactor = 0.06;
		controls.enablePan = true;
		controls.screenSpacePanning = false;
		controls.minZoom = 0.8;
		controls.maxZoom = 1.95;
		controls.minPolarAngle = 0.45;
		controls.maxPolarAngle = 1.44;
		controls.rotateSpeed = 0.55;
		controls.zoomSpeed = 0.78;
		controls.update();

		scene.add(new THREE.HemisphereLight('#f8fff0', '#788b70', 1.65));
		const sun = new THREE.DirectionalLight('#fff0d5', 3.1);
		sun.position.set(-48, 100, 42);
		sun.castShadow = true;
		sun.shadow.mapSize.set(2048, 2048);
		sun.shadow.camera.left = -82;
		sun.shadow.camera.right = 82;
		sun.shadow.camera.top = 82;
		sun.shadow.camera.bottom = -82;
		sun.shadow.bias = -0.0004;
		scene.add(sun);
		const fill = new THREE.DirectionalLight('#d6edff', 0.65);
		fill.position.set(60, 48, -65);
		scene.add(fill);

		const groundMat = new THREE.MeshStandardMaterial({ color: '#e7d9ad', roughness: 0.95 });
		const grounds = new THREE.Mesh(new THREE.BoxGeometry(132, 1.5, 99), groundMat);
		grounds.position.y = -0.85;
		grounds.receiveShadow = true;
		scene.add(grounds);

		const border = new THREE.Mesh(
			new THREE.BoxGeometry(134, 1.2, 101),
			new THREE.MeshStandardMaterial({ color: '#d2c79d', roughness: 1 })
		);
		border.position.y = -1.8;
		border.receiveShadow = true;
		scene.add(border);

		const lawnMat = new THREE.MeshStandardMaterial({ color: '#80b94b', roughness: 0.96 });
		const darkLawnMat = new THREE.MeshStandardMaterial({ color: '#67a844', roughness: 0.96 });
		const gardenMat = new THREE.MeshStandardMaterial({ color: '#91c65d', roughness: 0.98 });
		const roadMat = new THREE.MeshStandardMaterial({ color: '#cbbd92', roughness: 0.92 });
		const pathMat = new THREE.MeshStandardMaterial({ color: '#f1e8c9', roughness: 0.96 });

		addRoundedPatch(THREE, scene, -4, -25, 49, 19, 1.8, darkLawnMat);
		addRoundedPatch(THREE, scene, -27, -3, 26, 26, 1.6, lawnMat);
		addRoundedPatch(THREE, scene, 34, -15, 28, 34, 1.6, gardenMat);
		addRoundedPatch(THREE, scene, 47, 31, 29, 27, 1.6, lawnMat);
		addRoundedPatch(THREE, scene, -27, 43, 62, 15, 1.7, darkLawnMat);
		addRoundedPatch(THREE, scene, 35, 44, 39, 12, 1.7, darkLawnMat);
		addRoundedPatch(THREE, scene, -19, 15, 28, 14, 1.4, gardenMat);
		addRoundedPatch(THREE, scene, 12, -25, 12, 9, 1.4, lawnMat);
		addRoundedPatch(THREE, scene, 49, -34, 17, 14, 1.5, '#89be54');

		addTrack(THREE, scene);
		addBasketballCourt(THREE, scene, -52, 29);
		addRoad(THREE, scene, [[-61, 24], [-47, 22], [-32, 18], [-17, 13], [-3, 14], [16, 15], [38, 12], [58, 7]], 4.2, roadMat);
		addRoad(THREE, scene, [[-58, -1], [-43, -3], [-26, -3], [-12, 2], [2, 4], [20, 4], [42, 6], [61, 11]], 3.4, roadMat);
		addRoad(THREE, scene, [[-14, -44], [-12, -30], [-11, -13], [-9, 2], [-7, 18], [-6, 31], [-4, 46]], 4.1, roadMat);
		addRoad(THREE, scene, [[-43, 39], [-29, 35], [-17, 28], [-6, 23], [11, 21], [28, 22], [47, 24], [62, 27]], 3.8, roadMat);
		addRoad(THREE, scene, [[8, -40], [20, -34], [32, -30], [44, -25], [56, -15], [61, -3]], 3.4, roadMat);

		addPath(THREE, scene, [[-22, -31], [-13, -27], [-2, -29], [7, -22], [16, -24], [23, -30]], 0.75, pathMat);
		addPath(THREE, scene, [[-22, -27], [-14, -20], [-4, -21], [7, -26], [18, -20], [23, -16]], 0.75, pathMat);
		addPath(THREE, scene, [[-14, -35], [-8, -29], [-5, -19], [-2, -12]], 0.7, pathMat);
		addPath(THREE, scene, [[34, 29], [43, 26], [53, 28], [60, 33]], 0.8, pathMat);
		addPath(THREE, scene, [[33, 33], [42, 38], [52, 37], [61, 34]], 0.8, pathMat);

		addGate(THREE, scene, '北门', 47, -46, true);
		addGate(THREE, scene, '西门', -63, 20, false);
		addGate(THREE, scene, '南门', -4, 49, true);

		for (const building of buildings) addBuilding(THREE, scene, building);

		addCourtMarker(THREE, scene, '篮球场', -52, 29, 5.8);
		addCourtMarker(THREE, scene, '西操场', -53, 4, 4.2);
		addGardenCaption(THREE, scene, '北疆白桦林', 48, 18);
		addGardenCaption(THREE, scene, '逐梦草原', 49, 31);
		addGardenCaption(THREE, scene, '校园主路', -6, -9);

		addTrees(THREE, scene);
		addFountain(THREE, scene, -18, 20);
		addMonument(THREE, scene, -14, 17);

		const hub = buildings.find((building) => building.id === 'service-center')!;
		const flowTargets = [
			buildings.find((building) => building.id === 'library')!,
			buildings.find((building) => building.id === 'deji')!,
			buildings.find((building) => building.id === 'east-dorm-3')!,
			buildings.find((building) => building.id === 'dorm-4')!,
			buildings.find((building) => building.id === 'canteen-west')!,
			buildings.find((building) => building.id === 'lide-c')!
		];
		const flowGroups = flowTargets.map((building, index) =>
			addFlow(THREE, scene, hub, building, index)
		);

		const raycaster = new THREE.Raycaster();
		const pointer = new THREE.Vector2();
		let pickables: InstanceType<typeof THREE.Object3D>[] = [];
		const interactionTargets = new Map<InstanceType<typeof THREE.Object3D>, Building>();
		for (const node of scene.children) {
			node.traverse((object) => {
				if (object instanceof THREE.Mesh && object.userData.building) {
					interactionTargets.set(object, object.userData.building as Building);
				}
			});
		}
		pickables = [...interactionTargets.keys()];
		const pickMap = new Map(pickables.map((mesh) => [mesh, interactionTargets.get(mesh)!]));

		function onPointerDown(event: PointerEvent) {
			const rect = canvas.getBoundingClientRect();
			pointer.x = ((event.clientX - rect.left) / rect.width) * 2 - 1;
			pointer.y = -((event.clientY - rect.top) / rect.height) * 2 + 1;
			raycaster.setFromCamera(pointer, camera);
			const hit = raycaster.intersectObjects(pickables, false)[0];
			if (hit?.object) {
				const building = pickMap.get(hit.object);
				if (building) selectedBuilding = building;
			}
		}
		canvas.addEventListener('pointerdown', onPointerDown);

		const resizeObserver = new ResizeObserver(() => {
			const width = Math.max(canvasWrap.clientWidth, 1);
			const height = Math.max(canvasWrap.clientHeight, 1);
			const aspect = width / height;
			const frustumHeight = Math.max(108, 142 / aspect);
			camera.zoom = Math.min(1.04, Math.max(1, aspect / 1.22));
			camera.left = (-frustumHeight * aspect) / 2;
			camera.right = (frustumHeight * aspect) / 2;
			camera.top = frustumHeight / 2;
			camera.bottom = -frustumHeight / 2;
			camera.updateProjectionMatrix();
			renderer.setSize(width, height, false);
			renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.75));
		});
		resizeObserver.observe(canvasWrap);

		const clock = new THREE.Clock();
		const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		let frame = 0;
		function animate() {
			frame = window.requestAnimationFrame(animate);
			const elapsed = clock.getElapsedTime();
			for (const flow of flowGroups) {
				flow.particles.forEach((particle, index) => {
					const phase = (elapsed * flow.speed + index / flow.particles.length) % 1;
					const t = particle.userData.reverse ? 1 - phase : phase;
					const point = flow.curve.getPointAt(t);
					particle.position.copy(point);
				});
			}
			controls.update();
			renderer.render(scene, camera);
		}
		if (!reduceMotion) animate();
		else renderer.render(scene, camera);

		function dispose() {
			window.cancelAnimationFrame(frame);
			resizeObserver.disconnect();
			canvas.removeEventListener('pointerdown', onPointerDown);
			controls.dispose();
			renderer.dispose();
			scene.traverse((object) => {
				if (object instanceof THREE.Mesh || object instanceof THREE.Line) {
					object.geometry.dispose();
					if (Array.isArray(object.material)) object.material.forEach((material) => material.dispose());
					else object.material.dispose();
				}
				if (object instanceof THREE.Sprite && object.material.map) {
					object.material.map.dispose();
					object.material.dispose();
				}
			});
		}

		selectedBuilding = hub;

		return {
			dispose,
			resetView: () => {
				camera.position.copy(initialPosition);
				controls.target.copy(target);
				camera.zoom = Math.min(1.04, Math.max(1, canvasWrap.clientWidth / Math.max(canvasWrap.clientHeight, 1) / 1.22));
				camera.updateProjectionMatrix();
				controls.update();
			}
		};
	}

	function addRoundedPatch(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, x: number, z: number, width: number, depth: number, radius: number, material: InstanceType<typeof import('three')['MeshStandardMaterial']> | string) {
		const shape = new THREE.Shape();
		const left = x - width / 2;
		const right = x + width / 2;
		const top = -z - depth / 2;
		const bottom = -z + depth / 2;
		shape.moveTo(left + radius, top);
		shape.lineTo(right - radius, top);
		shape.quadraticCurveTo(right, top, right, top + radius);
		shape.lineTo(right, bottom - radius);
		shape.quadraticCurveTo(right, bottom, right - radius, bottom);
		shape.lineTo(left + radius, bottom);
		shape.quadraticCurveTo(left, bottom, left, bottom - radius);
		shape.lineTo(left, top + radius);
		shape.quadraticCurveTo(left, top, left + radius, top);
		const mesh = new THREE.Mesh(
			new THREE.ShapeGeometry(shape),
			typeof material === 'string' ? new THREE.MeshStandardMaterial({ color: material, roughness: 1 }) : material
		);
		mesh.rotation.x = -Math.PI / 2;
		mesh.position.y = 0.015;
		mesh.receiveShadow = true;
		scene.add(mesh);
	}

	function addGroundRibbon(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, coords: [number, number][], width: number, y: number, material: InstanceType<typeof import('three')['MeshStandardMaterial']>) {
		const points = coords.map(([x, z]) => new THREE.Vector3(x, y, z));
		const curve = new THREE.CatmullRomCurve3(points);
		const samples = curve.getPoints(Math.max(12, coords.length * 8));
		const vertices: number[] = [];
		const indices: number[] = [];
		for (let index = 0; index < samples.length; index += 1) {
			const before = samples[Math.max(0, index - 1)];
			const after = samples[Math.min(samples.length - 1, index + 1)];
			const dx = after.x - before.x;
			const dz = after.z - before.z;
			const length = Math.hypot(dx, dz) || 1;
			const px = (-dz / length) * width / 2;
			const pz = (dx / length) * width / 2;
			vertices.push(samples[index].x + px, y, samples[index].z + pz);
			vertices.push(samples[index].x - px, y, samples[index].z - pz);
			if (index < samples.length - 1) {
				const base = index * 2;
				indices.push(base, base + 1, base + 2, base + 1, base + 3, base + 2);
			}
		}
		const geometry = new THREE.BufferGeometry();
		geometry.setAttribute('position', new THREE.Float32BufferAttribute(vertices, 3));
		geometry.setIndex(indices);
		geometry.computeVertexNormals();
		const mesh = new THREE.Mesh(geometry, material);
		mesh.receiveShadow = true;
		scene.add(mesh);
	}

	function addRoad(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, coords: [number, number][], width: number, material: InstanceType<typeof import('three')['MeshStandardMaterial']>) {
		addGroundRibbon(THREE, scene, coords, width, 0.045, material);
	}

	function addPath(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, coords: [number, number][], width: number, material: InstanceType<typeof import('three')['MeshStandardMaterial']>) {
		addGroundRibbon(THREE, scene, coords, width, 0.065, material);
	}

	function addTrack(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>) {
		const outer = new THREE.Shape();
		outer.absellipse(-52, 4, 10.5, 18, 0, Math.PI * 2, false, 0);
		const inner = new THREE.Path();
		inner.absellipse(-52, 4, 7.4, 14.8, 0, Math.PI * 2, true, 0);
		outer.holes.push(inner);
		const track = new THREE.Mesh(
			new THREE.ShapeGeometry(outer, 48),
			new THREE.MeshStandardMaterial({ color: '#c55238', roughness: 0.87 })
		);
		track.rotation.x = -Math.PI / 2;
		track.position.y = 0.13;
		track.receiveShadow = true;
		scene.add(track);

		const field = new THREE.Mesh(
			new THREE.CircleGeometry(1, 48),
			new THREE.MeshStandardMaterial({ color: '#5d9d45', roughness: 1 })
		);
		field.rotation.x = -Math.PI / 2;
		field.position.set(-52, 0.15, -4);
		field.scale.set(7.15, 14.55, 1);
		field.receiveShadow = true;
		scene.add(field);

		for (const radius of [8.25, 9.55]) {
			const points = Array.from({ length: 100 }, (_, index) => {
				const angle = (index / 100) * Math.PI * 2;
				return new THREE.Vector3(-52 + Math.cos(angle) * radius, 0.18, -4 + Math.sin(angle) * radius * 1.56);
			});
			const line = new THREE.LineLoop(
				new THREE.BufferGeometry().setFromPoints(points),
				new THREE.LineBasicMaterial({ color: '#f4e7c6', transparent: true, opacity: 0.82 })
			);
			scene.add(line);
		}

		const pitch = new THREE.Mesh(
			new THREE.PlaneGeometry(9.2, 17),
			new THREE.MeshStandardMaterial({ color: '#4c8d3f', roughness: 1 })
		);
		pitch.rotation.x = -Math.PI / 2;
		pitch.position.set(-52, 0.17, -4);
		scene.add(pitch);
	}

	function addBasketballCourt(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, x: number, z: number) {
		const court = new THREE.Mesh(
			new THREE.BoxGeometry(14, 0.18, 7),
			new THREE.MeshStandardMaterial({ color: '#ba6c52', roughness: 0.9 })
		);
		court.position.set(x, 0.16, z);
		court.receiveShadow = true;
		scene.add(court);
		for (let lane = -1; lane <= 1; lane += 1) {
			const marking = new THREE.Mesh(
				new THREE.BoxGeometry(0.12, 0.03, 6.8),
				new THREE.MeshStandardMaterial({ color: '#efddba', roughness: 1 })
			);
			marking.position.set(x + lane * 4.6, 0.27, z);
			scene.add(marking);
		}
	}

	function addBuilding(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, building: Building) {
		const group = new THREE.Group();
		group.position.set(building.x, 0.12, building.z);
		group.userData.building = building;

		const palettes = {
			dorm: ['#d89269', '#b66e50', '#efd1a3'],
			academic: ['#8bb6bd', '#5d8993', '#d9e4d4'],
			service: ['#bac88a', '#839b63', '#e2dfb7'],
			dining: ['#9ab8b1', '#688d87', '#e8dfc2'],
			culture: ['#b48d69', '#8f6f51', '#e7cfac']
		};
		const [wallColor, roofColor, trimColor] = palettes[building.kind];
		const wallMat = new THREE.MeshStandardMaterial({ color: wallColor, roughness: 0.86 });
		const roofMat = new THREE.MeshStandardMaterial({ color: roofColor, roughness: 0.82 });
		const trimMat = new THREE.MeshStandardMaterial({ color: trimColor, roughness: 0.88 });
		const glassMat = new THREE.MeshStandardMaterial({ color: '#385c63', roughness: 0.42, metalness: 0.15 });
		const baseMat = new THREE.MeshStandardMaterial({ color: '#d0c296', roughness: 0.96 });

		const foundation = new THREE.Mesh(new THREE.BoxGeometry(building.width + 0.8, 0.4, building.depth + 0.8), baseMat);
		foundation.position.y = 0.2;
		foundation.castShadow = true;
		foundation.receiveShadow = true;
		group.add(foundation);

		const body = new THREE.Mesh(
			new THREE.BoxGeometry(building.width, building.height, building.depth),
			wallMat
		);
		body.position.y = building.height / 2 + 0.43;
		body.castShadow = true;
		body.receiveShadow = true;
		body.userData.building = building;
		group.add(body);

		const roof = new THREE.Mesh(
			new THREE.BoxGeometry(building.width + 0.45, 0.42, building.depth + 0.45),
			roofMat
		);
		roof.position.y = building.height + 0.68;
		roof.castShadow = true;
		group.add(roof);

		const levels = Math.max(1, Math.floor(building.height / 1.28));
		const columns = Math.max(2, Math.floor(building.width / 1.35));
		for (let level = 0; level < levels; level += 1) {
			const windowY = 0.95 + level * (building.height - 0.35) / levels;
			for (let column = 0; column < columns; column += 1) {
				const windowX = -building.width / 2 + 0.75 + column * (building.width - 1.5) / Math.max(1, columns - 1);
				const windowMesh = new THREE.Mesh(new THREE.BoxGeometry(0.46, 0.42, 0.08), glassMat);
				windowMesh.position.set(windowX, windowY, building.depth / 2 + 0.055);
				group.add(windowMesh);

				if (building.width > 8) {
					const sideWindow = new THREE.Mesh(new THREE.BoxGeometry(0.08, 0.42, 0.46), glassMat);
					sideWindow.position.set(building.width / 2 + 0.055, windowY, -building.depth / 2 + 0.72 + column * Math.max(0.8, (building.depth - 1.2) / Math.max(1, columns - 1)));
					group.add(sideWindow);
				}
			}
		}

		const entrance = new THREE.Mesh(
			new THREE.BoxGeometry(Math.min(2, building.width * 0.3), 1.05, 0.15),
			glassMat
		);
		entrance.position.set(0, 0.9, building.depth / 2 + 0.07);
		group.add(entrance);
		const awning = new THREE.Mesh(new THREE.BoxGeometry(Math.min(3.5, building.width * 0.62), 0.23, 1.1), trimMat);
		awning.position.set(0, 1.58, building.depth / 2 + 0.46);
		awning.castShadow = true;
		group.add(awning);

		const hitTarget = new THREE.Mesh(
			new THREE.BoxGeometry(building.width + 1.3, building.height + 3.5, building.depth + 1.3),
			new THREE.MeshBasicMaterial({ transparent: true, opacity: 0, colorWrite: false, depthWrite: false })
		);
		hitTarget.position.y = building.height / 2 + 0.8;
		hitTarget.userData.building = building;
		group.add(hitTarget);

		group.add(makeLabelSprite(THREE, building.name, building.id === 'service-center'));
		const label = group.children[group.children.length - 1] as InstanceType<typeof THREE.Sprite>;
		label.position.set(0, building.height + 2.3, 0);
		label.userData.building = building;
		scene.add(group);
	}

	function makeLabelSprite(THREE: typeof import('three'), text: string, highlight = false) {
		const canvas = document.createElement('canvas');
		canvas.width = 512;
		canvas.height = 128;
		const context = canvas.getContext('2d')!;
		context.scale(2, 2);
		const width = 246;
		const height = 52;
		context.fillStyle = highlight ? '#175c57' : '#b97622';
		drawRoundRect(context, 7, 6, width - 14, height - 12, 9);
		context.fill();
		context.strokeStyle = '#fff4dc';
		context.lineWidth = 1.5;
		context.stroke();
		context.fillStyle = '#fffdf4';
		context.font = '600 50px "Microsoft YaHei", sans-serif';
		context.textAlign = 'center';
		context.textBaseline = 'middle';
		context.fillText(text, width / 2, height / 2 + 1, width - 28);
		const texture = new THREE.CanvasTexture(canvas);
		texture.colorSpace = THREE.SRGBColorSpace;
		const sprite = new THREE.Sprite(new THREE.SpriteMaterial({ map: texture, transparent: true, depthTest: false, toneMapped: false }));
		sprite.scale.set(8.2, 2.4, 1);
		sprite.renderOrder = 5;
		return sprite;
	}

	function drawRoundRect(context: CanvasRenderingContext2D, x: number, y: number, width: number, height: number, radius: number) {
		context.beginPath();
		context.moveTo(x + radius, y);
		context.arcTo(x + width, y, x + width, y + height, radius);
		context.arcTo(x + width, y + height, x, y + height, radius);
		context.arcTo(x, y + height, x, y, radius);
		context.arcTo(x, y, x + width, y, radius);
		context.closePath();
	}

	function addFlow(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, source: Building, destination: Building, index: number) {
		const start = new THREE.Vector3(source.x, 1.8, source.z);
		const end = new THREE.Vector3(destination.x, 1.8, destination.z);
		const midX = (source.x + destination.x) / 2;
		const midZ = (source.z + destination.z) / 2;
		const lift = 9 + (index % 3) * 2.4;
		const curve = new THREE.QuadraticBezierCurve3(start, new THREE.Vector3(midX + 1.5, lift, midZ), end);
		const track = new THREE.Mesh(
			new THREE.TubeGeometry(curve, 52, 0.07, 5, false),
			new THREE.MeshBasicMaterial({ color: '#4d9a89', transparent: true, opacity: 0.54 })
		);
		scene.add(track);

		const particles: InstanceType<typeof THREE.Mesh>[] = [];
		for (let direction = 0; direction < 2; direction += 1) {
			for (let indexInDirection = 0; indexInDirection < 3; indexInDirection += 1) {
				const particle = new THREE.Mesh(
					new THREE.SphereGeometry(direction === 0 ? 0.32 : 0.23, 12, 10),
					new THREE.MeshBasicMaterial({
						color: direction === 0 ? '#df8f3f' : '#28a99b',
						toneMapped: false
					})
				);
				particle.userData.reverse = direction === 1;
				particles.push(particle);
				scene.add(particle);
			}
		}
		return { curve, particles, speed: 0.08 + (index % 2) * 0.022 };
	}

	function addTrees(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>) {
		const positions: [number, number, number][] = [
			[-21, -31, 1], [-14, -33, 1.1], [-8, -25, 0.9], [-3, -32, 1.05], [5, -28, 1.15], [13, -33, 0.9],
			[-20, -22, 0.8], [-8, -24, 0.95], [2, -19, 0.9], [14, -26, 1.05], [20, -30, 0.9],
			[-43, 43, 1.05], [-35, 44, 0.9], [-26, 42, 1.1], [-17, 44, 0.95], [-8, 43, 1.1], [1, 44, 0.85],
			[31, 43, 0.9], [40, 43, 1.1], [49, 43, 0.95], [57, 42, 1.05],
			[42, 20, 0.9], [52, 17, 1.05], [57, 21, 0.95], [46, 36, 0.8], [56, 34, 1],
			[-17, 17, 0.8], [-22, 12, 0.9], [-18, 24, 0.85], [-6, -18, 0.85]
		];
		const trunkMaterial = new THREE.MeshStandardMaterial({ color: '#795a3d', roughness: 0.92 });
		const crownMaterials = [
			new THREE.MeshStandardMaterial({ color: '#4e8b48', roughness: 0.95 }),
			new THREE.MeshStandardMaterial({ color: '#73a94e', roughness: 0.95 }),
			new THREE.MeshStandardMaterial({ color: '#8fbc56', roughness: 0.95 })
		];
		for (const [x, z, scale] of positions) {
			const tree = new THREE.Group();
			const trunk = new THREE.Mesh(new THREE.CylinderGeometry(0.18 * scale, 0.25 * scale, 1.35 * scale, 7), trunkMaterial);
			trunk.position.y = 0.72 * scale;
			trunk.castShadow = true;
			tree.add(trunk);
			for (let level = 0; level < 3; level += 1) {
				const crown = new THREE.Mesh(
					new THREE.ConeGeometry((1.15 - level * 0.14) * scale, 1.5 * scale, 7),
					crownMaterials[Math.abs(Math.round(x + z) + level) % crownMaterials.length]
				);
				crown.position.y = (1.5 + level * 0.74) * scale;
				crown.castShadow = true;
				tree.add(crown);
			}
			tree.position.set(x, 0.08, z);
			scene.add(tree);
		}
	}

	function addFountain(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, x: number, z: number) {
		const basin = new THREE.Mesh(
			new THREE.CylinderGeometry(2.1, 2.1, 0.5, 32),
			new THREE.MeshStandardMaterial({ color: '#d3c18c', roughness: 0.7 })
		);
		basin.position.set(x, 0.34, z);
		basin.receiveShadow = true;
		scene.add(basin);
		const water = new THREE.Mesh(
			new THREE.CylinderGeometry(1.72, 1.72, 0.16, 32),
			new THREE.MeshStandardMaterial({ color: '#55a9ab', roughness: 0.2, metalness: 0.1 })
		);
		water.position.set(x, 0.66, z);
		scene.add(water);
	}

	function addMonument(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, x: number, z: number) {
		const base = new THREE.Mesh(
			new THREE.CylinderGeometry(1.25, 1.4, 0.55, 12),
			new THREE.MeshStandardMaterial({ color: '#c6a76c', roughness: 0.8 })
		);
		base.position.set(x, 0.42, z);
		base.castShadow = true;
		scene.add(base);
		const pillar = new THREE.Mesh(
			new THREE.CylinderGeometry(0.34, 0.62, 3.1, 8),
			new THREE.MeshStandardMaterial({ color: '#8f6847', roughness: 0.77 })
		);
		pillar.position.set(x, 2.2, z);
		pillar.castShadow = true;
		scene.add(pillar);
	}

	function addGate(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, label: string, x: number, z: number, vertical: boolean) {
		const material = new THREE.MeshStandardMaterial({ color: '#75847d', roughness: 0.82 });
		for (const offset of [-1.7, 1.7]) {
			const post = new THREE.Mesh(new THREE.BoxGeometry(0.7, 5, 0.8), material);
			post.position.set(x + (vertical ? offset : 0), 2.2, z + (vertical ? 0 : offset));
			post.castShadow = true;
			scene.add(post);
		}
		const sprite = makeLabelSprite(THREE, label);
		sprite.scale.set(4.6, 1.15, 1);
		sprite.position.set(x, 5.4, z);
		scene.add(sprite);
	}

	function addCourtMarker(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, text: string, x: number, z: number, height: number) {
		const sprite = makeLabelSprite(THREE, text);
		sprite.scale.set(5.9, 1.48, 1);
		sprite.position.set(x, height, z);
		scene.add(sprite);
	}

	function addGardenCaption(THREE: typeof import('three'), scene: InstanceType<typeof import('three')['Scene']>, text: string, x: number, z: number) {
		const sprite = makeLabelSprite(THREE, text);
		sprite.scale.set(6.4, 1.6, 1);
		sprite.position.set(x, 4.4, z);
		scene.add(sprite);
	}
</script>

<div class="campus-layout">
	<section class="campus-map" aria-label="三维校园运行态势">
		<div class="map-toolbar">
			<div class="map-live"><span></span><Radio size={15} />数据流动演示</div>
			<div class="map-actions">
				<span class="map-direction"><ArrowUpRight size={14} />工单上报</span>
				<span class="map-direction"><ArrowDownLeft size={14} />进度通知</span>
				<button class="map-button" type="button" aria-label="重置三维视角" onclick={resetView}><LocateFixed size={15} />复位视角</button>
			</div>
		</div>
		<div class="canvas-wrap" bind:this={canvasWrap}>
			<canvas bind:this={canvas} aria-label="校园建筑三维模型，可拖动旋转、滚轮缩放，点击建筑查看关联工单"></canvas>
			{#if !sceneReady && !sceneError}<div class="scene-loading"><span class="scene-loader"></span>正在构建校园模型…</div>{/if}
			{#if sceneError}<div class="scene-error">{sceneError}</div>{/if}
			<div class="map-north" aria-label="北向"><span>北</span><i></i></div>
			<div class="map-caption"><MapIcon size={14} /><span>内蒙古建筑职业技术大学 · 校园空间模型</span></div>
			<div class="map-scale" aria-hidden="true"><span></span><small>示意尺度</small></div>
		</div>
		<div class="map-footer">
			<div class="map-legend">
				<span><i class="legend-building"></i>教学 / 实训</span>
				<span><i class="legend-dorm"></i>生活服务</span>
				<span><i class="legend-park"></i>绿地空间</span>
				<span><i class="legend-flow"></i>双向信息流</span>
			</div>
			<span class="map-disclaimer">楼宇为示意建模；工单位置以实际填报信息为准</span>
		</div>
	</section>

	<aside class="campus-rail">
		<section class="selection-panel" aria-live="polite">
			<div class="rail-heading"><span><Building2 size={15} />空间详情</span><span class="selection-indicator"></span></div>
			{#if selectedBuilding}
				<div class="selected-building">
					<span class="building-kind">{selectedBuilding.kind === 'dorm' ? '生活区' : selectedBuilding.kind === 'academic' ? '教学实训' : selectedBuilding.kind === 'service' ? '服务保障' : selectedBuilding.kind === 'dining' ? '餐饮服务' : '文化空间'}</span>
					<h2>{selectedBuilding.name}</h2>
					<div class="building-stats">
						<div><small>关联工单</small><strong>{selectedTickets.length}</strong></div>
						<div><small>在办工单</small><strong>{selectedTickets.filter((ticket) => ticket.status !== 'resolved').length}</strong></div>
					</div>
					{#if selectedTickets.length > 0}
						<div class="linked-tickets">
							{#each selectedTickets.slice(0, 3) as ticket (ticket.id)}
								<div class="linked-ticket"><strong>{ticket.title}</strong><span>{ticket.ticket_key} · {statusText[ticket.status]}</span></div>
							{/each}
						</div>
					{:else}
						<p class="location-empty">目前工单数据没有明确匹配到该楼栋的地点记录。</p>
					{/if}
				</div>
			{:else}
				<div class="selection-empty"><Building2 size={20} /><p>选择场景中的建筑查看关联信息</p></div>
			{/if}
		</section>

		<section class="live-tickets">
			<div class="rail-heading"><span><Activity size={15} />最新工单</span><span class="ticket-total">{tickets.length}</span></div>
			{#if newestTickets.length}
				<div class="ticket-feed">
					{#each newestTickets as ticket (ticket.id)}
						<div class="feed-item">
							<div class="feed-marker" class:urgent={ticket.priority === 'urgent'} class:resolved={ticket.status === 'resolved'}></div>
							<div class="feed-copy"><span>{ticket.ticket_key} · {ticket.category}</span><strong>{ticket.title}</strong><small>{ticket.requester_name} · {statusText[ticket.status]}</small></div>
						</div>
					{/each}
				</div>
			{:else}
				<div class="feed-empty"><TicketCheck size={17} /><span>暂无工单数据</span></div>
			{/if}
		</section>

		<div class="stream-note"><Waves size={16} /><span>模型中的双向光点用于展示工单上报与进度通知路径，不代表实时设备定位。</span></div>
	</aside>
</div>

<style>
	.campus-layout { display: grid; grid-template-columns: minmax(0, 1fr) 276px; gap: 22px; align-items: stretch; min-width: 0; }
	.campus-map { display: flex; min-width: 0; flex-direction: column; }
	.map-toolbar { display: flex; min-height: 41px; align-items: center; justify-content: space-between; gap: 16px; padding: 0 0 9px; }
	.map-live, .map-actions, .map-direction, .map-button { display: flex; align-items: center; }
	.map-live { gap: 7px; color: #3f6059; font-size: 11px; font-weight: 600; }
	.map-live > span { width: 7px; height: 7px; border-radius: 50%; background: #31a987; box-shadow: 0 0 0 3px #31a9871c; }
	.map-actions { gap: 14px; }
	.map-direction { gap: 5px; color: #657874; font-size: 10px; white-space: nowrap; }
	.map-direction:first-child :global(svg) { color: #cf8a3e; }
	.map-direction:nth-child(2) :global(svg) { color: #23968c; }
	.map-button { min-height: 31px; gap: 6px; padding: 0 9px; border: 1px solid #dce4da; border-radius: 4px; color: #51635e; background: #fbfcf7; font-size: 10px; cursor: pointer; }
	.map-button:hover { color: #176f64; border-color: #a9ccc0; background: #f2f9f4; }
	.canvas-wrap { position: relative; flex: 1; min-height: 500px; overflow: hidden; background: #eaf1e9; }
	.canvas-wrap canvas { display: block; width: 100%; height: 100%; touch-action: none; }
	.map-north { position: absolute; top: 16px; right: 18px; display: flex; align-items: center; flex-direction: column; gap: 3px; color: #53655e; font-size: 9px; pointer-events: none; }
	.map-north i { display: block; width: 0; height: 0; border-right: 5px solid transparent; border-bottom: 11px solid #678177; border-left: 5px solid transparent; }
	.map-caption { position: absolute; bottom: 14px; left: 15px; display: flex; align-items: center; gap: 6px; color: #566c61; font-size: 9px; pointer-events: none; }
	.map-scale { position: absolute; right: 18px; bottom: 17px; display: grid; justify-items: center; gap: 3px; color: #647267; font-size: 9px; pointer-events: none; }
	.map-scale span { width: 44px; height: 6px; border-right: 1px solid #697d6f; border-bottom: 1px solid #697d6f; border-left: 1px solid #697d6f; }
	.scene-loading, .scene-error { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 12px; color: #596e62; background: #eaf1e9; font-size: 12px; }
	.scene-error { color: #984e43; }
	.scene-loader { width: 26px; height: 26px; border: 2px solid #c9d9c8; border-top-color: #20887a; border-radius: 50%; animation: spin .8s linear infinite; }
	@keyframes spin { to { transform: rotate(360deg); } }
	.map-footer { display: flex; min-height: 38px; align-items: center; justify-content: space-between; gap: 12px; border-bottom: 1px solid #e4e9e2; }
	.map-legend { display: flex; flex-wrap: wrap; gap: 13px; }
	.map-legend > span { display: flex; align-items: center; gap: 5px; color: #74817a; font-size: 9px; white-space: nowrap; }
	.map-legend i { display: block; width: 7px; height: 7px; border-radius: 2px; }
	.legend-building { background: #729fa4; }
	.legend-dorm { background: #d08c62; }
	.legend-park { background: #7db653; }
	.legend-flow { background: #34a598; }
	.map-disclaimer { color: #8c9890; font-size: 9px; text-align: right; }
	.campus-rail { display: flex; min-width: 0; flex-direction: column; border-left: 1px solid #e3e9e3; }
	.selection-panel, .live-tickets { padding: 1px 0 16px 17px; }
	.live-tickets { border-top: 1px solid #e5eae4; padding-top: 15px; }
	.rail-heading { display: flex; align-items: center; justify-content: space-between; color: #4e625b; font-size: 11px; font-weight: 600; }
	.rail-heading > span:first-child { display: flex; align-items: center; gap: 7px; }
	.rail-heading :global(svg) { color: #4c8278; }
	.selection-indicator { width: 7px; height: 7px; border-radius: 50%; background: #d49b46; }
	.selected-building { padding-top: 15px; }
	.building-kind { display: inline-block; color: #74847b; font-size: 9px; }
	.selected-building h2 { margin: 5px 0 12px; color: #2e4641; font-size: 17px; line-height: 1.4; font-weight: 600; }
	.building-stats { display: grid; grid-template-columns: 1fr 1fr; border-top: 1px solid #e8ede7; border-bottom: 1px solid #e8ede7; }
	.building-stats > div { display: grid; gap: 3px; padding: 10px 0; }
	.building-stats > div + div { padding-left: 12px; border-left: 1px solid #e8ede7; }
	.building-stats small { color: #8a9790; font-size: 9px; }
	.building-stats strong { color: #304741; font-size: 18px; font-weight: 600; font-variant-numeric: tabular-nums; }
	.location-empty { margin: 12px 0 0; color: #8a9690; font-size: 10px; line-height: 1.65; }
	.linked-tickets { display: grid; gap: 10px; padding-top: 12px; }
	.linked-ticket { display: grid; gap: 4px; min-width: 0; }
	.linked-ticket strong { overflow: hidden; color: #50625b; font-size: 10px; font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
	.linked-ticket span { color: #96a19a; font-size: 9px; }
	.selection-empty { display: grid; justify-items: center; gap: 8px; padding: 27px 10px 13px; color: #92a098; }
	.selection-empty p { margin: 0; font-size: 10px; text-align: center; }
	.ticket-total { color: #526d64; font-size: 10px; font-variant-numeric: tabular-nums; }
	.ticket-feed { display: grid; gap: 1px; margin-top: 10px; }
	.feed-item { display: flex; gap: 9px; padding: 9px 0; border-bottom: 1px solid #edf0eb; }
	.feed-marker { width: 7px; height: 7px; flex: 0 0 auto; margin-top: 4px; border-radius: 50%; background: #d4983a; }
	.feed-marker.urgent { background: #ce6351; box-shadow: 0 0 0 3px #ce63511c; }
	.feed-marker.resolved { background: #80a28c; }
	.feed-copy { display: grid; min-width: 0; gap: 3px; }
	.feed-copy span { overflow: hidden; color: #8d9991; font-size: 8px; text-overflow: ellipsis; white-space: nowrap; }
	.feed-copy strong { overflow: hidden; color: #4c6058; font-size: 10px; font-weight: 500; text-overflow: ellipsis; white-space: nowrap; }
	.feed-copy small { color: #9aa49e; font-size: 9px; }
	.feed-empty { display: flex; align-items: center; gap: 8px; padding: 23px 0 8px; color: #8e9a93; font-size: 10px; }
	.stream-note { display: flex; gap: 8px; margin: auto 0 0; padding: 13px 12px 0 17px; border-top: 1px solid #e5eae4; color: #7e8b83; font-size: 9px; line-height: 1.6; }
	.stream-note :global(svg) { flex: 0 0 auto; margin-top: 1px; color: #4c9287; }

	@media (max-width: 1120px) {
		.campus-layout { grid-template-columns: minmax(0, 1fr) 235px; gap: 16px; }
		.selection-panel, .live-tickets { padding-left: 13px; }
		.stream-note { padding-left: 13px; }
	}
	@media (max-width: 860px) {
		.campus-layout { grid-template-columns: 1fr; }
		.canvas-wrap { min-height: 440px; }
		.campus-rail { display: grid; grid-template-columns: 1fr 1fr; gap: 0 18px; border-top: 1px solid #e3e9e3; border-left: 0; padding-top: 15px; }
		.selection-panel, .live-tickets { padding: 0 0 12px; }
		.live-tickets { border-top: 0; padding-top: 0; }
		.stream-note { grid-column: 1 / -1; margin-top: 5px; padding: 11px 0 0; }
	}
	@media (max-width: 620px) {
		.map-toolbar { align-items: flex-start; flex-direction: column; gap: 8px; padding-bottom: 10px; }
		.map-actions { width: 100%; gap: 11px; }
		.map-button { margin-left: auto; }
		.canvas-wrap { min-height: 360px; }
		.map-footer { align-items: flex-start; flex-direction: column; padding: 9px 0; }
		.map-legend { gap: 8px 10px; }
		.map-disclaimer { text-align: left; line-height: 1.5; }
		.campus-rail { grid-template-columns: 1fr; gap: 12px; }
		.live-tickets { border-top: 1px solid #e5eae4; padding-top: 13px; }
	}
	@media (prefers-reduced-motion: reduce) {
		.scene-loader { animation-duration: 0.01ms; }
	}
</style>
