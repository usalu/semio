import { expect, test } from "bun:test";
import { events } from "@react-three/fiber";
import { Box3, BufferGeometry, Float32BufferAttribute, Matrix4, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { SurfaceByteBudget, SurfacePreparationOwner } from "./surface-preparation-owner.ts";
import { pendingSurfacePreflight } from "./pending-surface-preflight.ts";
import { createCanvasActorAdapter } from "./world-canvas-gate-adapter.ts";
import fixture from "./surface-worker-ingress-fixture.json";

test("exact preparation lease gates real R3F ingress, then admits a fresh front hit", async () => {
  const calls: string[] = [], source = new EventTarget();
  const camera = new PerspectiveCamera(60, 1, .1, 100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  const state: any = { camera, raycaster: new Raycaster(), pointer: new Vector2(), size: { width: 100, height: 100 }, internal: { interaction: [], hovered: new Map(), capturedMap: new Map(), initialClick: [0, 0], initialHits: [], lastEvent: { current: null } }, onPointerMissed: () => calls.push("miss") };
  state.set = (fn: any) => Object.assign(state, typeof fn === "function" ? fn(state) : fn);
  const store: any = { getState: () => state, setState: state.set };
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.positions, 3));
  geometry.setIndex(fixture.indices);
  geometry.addGroup(0, 3, 0);
  const material = new MeshBasicMaterial(), front = new Mesh(geometry, material), rear = new Mesh();
  const budget = new SurfaceByteBudget(1024 * 1024), owner = new SurfacePreparationOwner(budget);
  const lease = { id: "front", revision: 1 };
  let pose = 1, consumer = 1, activeLease = lease, ready: Awaited<ReturnType<typeof owner.prepare>> | null = null;
  let resume!: () => void, sampled!: () => void;
  const held = new Promise<void>(resolve => { resume = resolve; });
  const entered = new Promise<void>(resolve => { sampled = resolve; });
  const preparing = owner.prepare(lease, front, { poseRevision: () => pose, consumerRevision: () => consumer, chunk: 1, maximumBytes: 1024, timeoutMs: 10000, yieldStep: () => { sampled(); return held; } }).then(index => { if (activeLease === lease) ready = index; else index.dispose(); return index; });
  const cached = new Box3(new Vector3(...fixture.bounds.slice(0, 3) as [number, number, number]), new Vector3(...fixture.bounds.slice(3) as [number, number, number]));
  const surface = { bounds: cached, matrixWorld: new Matrix4(), pending: () => ready === null || activeLease !== lease || pose !== 1 || consumer !== 1, current: () => activeLease === lease && pose === 1 && consumer === 1 };
  const adapter = createCanvasActorAdapter<any, any, any>({
    classify: () => "scene",
    pending: (_kind, event) => pendingSurfacePreflight([surface], camera, event.offsetX, event.offsetY, 100, 100, .1, 100) !== null,
    cancelCapture: () => {},
    captureRetired: () => true,
    pointerId: event => typeof event.pointerId === "number" ? event.pointerId : null,
  }, events as any);
  const manager = adapter.events(store); state.events = manager;
  front.raycast = (ray, hits) => {
    if (!ready) return;
    const r = ray.ray;
    const hit = ready.cast({ origin: r.origin.toArray() as [number, number, number], direction: r.direction.toArray() as [number, number, number], sides: 0, near: ray.near, far: ray.far });
    if (hit) hits.push({ distance: hit.distance, point: new Vector3(...hit.point), object: front, faceIndex: hit.faceIndex });
  };
  rear.raycast = (ray, hits) => hits.push({ distance: 5, point: ray.ray.at(5, new Vector3()), object: rear });
  (front as any).__r3f = { root: store, eventCount: 3, handlers: {
    onPointerMove: (event: any) => { calls.push("front-move"); event.stopPropagation(); },
    onPointerDown: (event: any) => { calls.push("front-down"); event.stopPropagation(); },
    onClick: (event: any) => { calls.push("front-click"); event.stopPropagation(); },
  } };
  (rear as any).__r3f = { root: store, eventCount: 3, handlers: { onPointerMove: () => calls.push("rear-move"), onPointerDown: () => calls.push("rear-down"), onClick: () => calls.push("rear-click") } };
  state.internal.interaction = [front, rear];
  manager.connect!(source as never);
  const emit = (type: string) => {
    const event = new Event(type); Object.assign(event, { pointerId: 7, offsetX: fixture.pointer[0], offsetY: fixture.pointer[1], buttons: 0 });
    source.dispatchEvent(event); return event;
  };
  try {
    await entered;
    expect(budget.used).toBeGreaterThan(0);
    const hover = emit("pointermove"), oldToken = adapter.gate.hoverToken();
    emit("pointerdown"); emit("pointerup");
    expect(calls).toEqual([]);
    resume();
    const index = await preparing;
    emit("click");
    expect(calls).toEqual([]);
    adapter.gate.recast(oldToken, hover, () => calls.push("replayed"));
    expect(calls).toEqual([]);
    emit("pointermove"); emit("pointerdown"); emit("click");
    expect(calls).toEqual(["front-move", "front-down", "front-click"]);
    const hit = index.cast({ origin: [0, 0, 0], direction: [0, 0, -1], sides: 0, near: .1, far: 100 });
    const oracle = new Raycaster(new Vector3(0, 0, 0), new Vector3(0, 0, -1), .1, 100);
    const direct: any[] = []; Mesh.prototype.raycast.call(front, oracle, direct);
    expect(hit?.distance).toBeCloseTo(direct[0].distance);
    const latestHover = emit("pointermove");
    const before = adapter.gate.hoverToken();
    expect(before).not.toBeNull();
    camera.position.x = 1; camera.updateMatrixWorld(); adapter.gate.invalidate();
    consumer++; activeLease = { id: "front", revision: 2 }; owner.cancel(lease);
    expect(pendingSurfacePreflight([surface], camera, 50, 50, 100, 100, .1, 100)).toBe(.1);
    adapter.gate.recast(before, latestHover, () => calls.push("stale"));
    expect(calls).toEqual(["front-move", "front-down", "front-click", "front-move"]);
    expect(budget.used).toBe(0);
    expect(() => index.cast({ origin: [0, 0, 0], direction: [0, 0, -1], sides: 0, near: .1, far: 100 })).toThrow();
  } finally { resume(); owner.dispose(); geometry.dispose(); material.dispose(); manager.disconnect?.(); }
});
