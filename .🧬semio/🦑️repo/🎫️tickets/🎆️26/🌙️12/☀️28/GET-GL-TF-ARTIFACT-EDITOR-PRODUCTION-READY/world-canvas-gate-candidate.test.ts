import { expect, test } from "bun:test";
import { events } from "@react-three/fiber";
import { Box3, Matrix4, Mesh, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { pendingSurfacePreflight } from "./pending-surface-preflight.ts";
import { createCaptureOwner } from "./world-canvas-gate-candidate.ts";
import { createCanvasActorAdapter } from "./world-canvas-gate-adapter.ts";

function fixture() {
  const calls: string[] = [], source = new EventTarget();
  const camera = new PerspectiveCamera(60, 1, .1, 100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  const state: any = { camera, raycaster: new Raycaster(), pointer: new Vector2(), size: { width: 100, height: 100 }, internal: { interaction: [], hovered: new Map(), capturedMap: new Map(), initialClick: [0, 0], initialHits: [], lastEvent: { current: null } }, onPointerMissed: () => calls.push("miss") };
  state.set = (fn: any) => Object.assign(state, typeof fn === "function" ? fn(state) : fn);
  const store: any = { getState: () => state, setState: state.set };
  let pending = true;
  const surface = { bounds: new Box3(new Vector3(-1, -1, -3), new Vector3(1, 1, -2)), matrixWorld: new Matrix4(), pending: () => pending, current: () => true };
  const captures = createCaptureOwner();
  const adapter = createCanvasActorAdapter<any, any, any>({
    classify: (_kind, event) => event.altKey ? "navigation" : "scene",
    pending: (_kind, event) => pendingSurfacePreflight([surface], camera, event.offsetX, event.offsetY, 100, 100, .1, 100) !== null,
    cancelCapture: event => { if (typeof event.pointerId === "number") captures.cancel(event.pointerId); },
    captureRetired: captures.retired,
    pointerId: event => typeof event.pointerId === "number" ? event.pointerId : null,
  }, events as any);
  const gate = adapter.gate;
  const manager = adapter.events(store);
  state.events = manager;
  const rear = new Mesh();
  rear.raycast = (ray, hits) => hits.push({ distance: 5, point: ray.ray.at(5, new Vector3()), object: rear });
  (rear as any).__r3f = { root: store, eventCount: 3, handlers: { onPointerDown: () => calls.push("rear-down"), onClick: () => calls.push("rear-click"), onPointerMove: () => calls.push("rear-move") } };
  state.internal.interaction = [rear];
  manager.connect!(source as never);
  source.addEventListener("pointerdown", (event: any) => { if (adapter.host("onPointerDown", { nativeEvent: event })) calls.push("host-down"); });
  source.addEventListener("dblclick", (event: any) => { if (gate.decide("onDoubleClick", event) === "scene") calls.push("host-double"); });
  source.addEventListener("pointerdown", (event: any) => { if (event.altKey) calls.push("orbit"); });
  const emit = (type: string, extra: Record<string, unknown> = {}) => {
    const event = new Event(type);
    Object.assign(event, { pointerId: 7, offsetX: 50, offsetY: 50, buttons: 0, altKey: false, ...extra });
    source.dispatchEvent(event);
    return event;
  };
  return { calls, source, state, manager, gate, captures, emit, pending: (v: boolean) => pending = v };
}

test("connected manager and host use one event decision while navigation remains connected", () => {
  const c = fixture();
  c.emit("pointerdown");
  c.emit("pointerup");
  c.emit("click");
  c.emit("dblclick");
  expect(c.calls).toEqual([]);
  c.emit("pointerdown", { altKey: true });
  expect(c.calls).toEqual(["orbit"]);
  c.pending(false);
  c.emit("pointerdown"); c.emit("click");
  expect(c.calls).toEqual(["orbit", "rear-down", "host-down", "rear-click"]);
});

test("capture owner cancels actor and releases capture; decision stays gated until acknowledged", () => {
  const c = fixture();
  const steps: string[] = [];
  let held = true;
  c.captures.register(7, { hasPointerCapture: () => held, releasePointerCapture: () => { held = false; steps.push("release"); } }, () => steps.push("cancel"));
  c.emit("pointerdown");
  expect(steps).toEqual(["cancel", "release"]);
  expect(c.captures.retired()).toBe(false);
  c.pending(false);
  c.emit("pointerup"); c.emit("click"); c.emit("pointerdown");
  expect(c.calls).toEqual([]);
  c.captures.acknowledge(7);
  c.emit("pointerdown"); c.emit("click");
  expect(c.calls).toEqual(["rear-down", "host-down", "rear-click"]);
});

test("pending hover cancels an already captured actor before accepting later events", () => {
  const c = fixture();
  const steps: string[] = [];
  c.captures.register(7, { hasPointerCapture: () => true, releasePointerCapture: () => steps.push("release") }, () => steps.push("cancel"));
  c.emit("pointermove");
  expect(steps).toEqual(["cancel", "release"]);
  expect(c.calls).toEqual([]);
  c.pending(false);
  c.emit("pointerdown");
  expect(c.calls).toEqual([]);
});

test("a pending press cannot be replayed as a hover when preparation finishes", () => {
  const c = fixture();
  const e = c.emit("pointermove");
  const token = c.gate.hoverToken();
  c.emit("pointerdown");
  c.pending(false);
  c.gate.recast(token, e, () => c.calls.push("recast"));
  expect(c.calls).toEqual([]);
});
