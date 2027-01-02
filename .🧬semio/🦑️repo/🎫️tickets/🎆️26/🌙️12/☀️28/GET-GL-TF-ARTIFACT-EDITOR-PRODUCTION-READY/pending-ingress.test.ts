import { expect, test } from "bun:test";
import { events } from "@react-three/fiber";
import { Mesh, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import fixture from "./pending-ingress-fixture.json";
import { ingress } from "./pending-ingress.ts";

function canvas() {
  const calls: string[] = [];
  const camera = new PerspectiveCamera(50, 1, 0.1, 100);
  camera.updateMatrixWorld();
  const raycaster = new Raycaster();
  const state: any = { camera, raycaster, pointer: new Vector2(), size: { width: 100, height: 100 }, internal: { interaction: [], hovered: new Map(), capturedMap: new Map(), initialClick: [0, 0], initialHits: [], lastEvent: { current: null } }, onPointerMissed: () => calls.push("miss") };
  const store: any = { getState: () => state, setState: (update: any) => Object.assign(state, typeof update === "function" ? update(state) : update) };
  const manager = events(store);
  state.events = manager;
  const rear = new Mesh();
  rear.raycast = (_ray, hits) => hits.push({ distance: fixture.rearDistance, point: new Vector3(0, 0, -fixture.rearDistance), object: rear });
  (rear as any).__r3f = { root: store, eventCount: 4, handlers: {
    onPointerDown: () => calls.push("down"), onClick: () => calls.push("click"), onPointerMove: () => calls.push("move"), onPointerMissed: () => calls.push("object-miss"),
  } };
  state.internal.interaction = [rear];
  const target = { setPointerCapture() {}, releasePointerCapture() {} };
  const event = { pointerId: fixture.pointerId, offsetX: 50, offsetY: 50, target, buttons: 0 };
  return { calls, state, manager, rear, event, target };
}


test("installed R3F routes a rear press and click without an ingress gate", () => {
  const c = canvas();
  c.manager.handlers!.onPointerDown(c.event as never);
  c.manager.handlers!.onClick(c.event as never);
  expect(c.calls).toEqual(["down", "click"]);
});

test("pending ingress withholds rear, miss, captured action and cancelled press; fresh input works", () => {
  const c = canvas();
  let pending = fixture.pending;
  const captured: any = { intersection: { object: c.rear, eventObject: c.rear, distance: fixture.rearDistance, point: new Vector3() }, target: c.target };
  c.state.internal.capturedMap.set(fixture.pointerId, new Map([[c.rear, captured]]));
  const cancel = (id: number) => c.state.internal.capturedMap.delete(id);
  const gate = ingress(c.manager, () => pending, cancel);
  gate.send("onPointerMove", c.event);
  gate.send("onPointerDown", c.event);
  expect(c.state.internal.capturedMap.size).toBe(0);
  pending = false;
  gate.send("onPointerUp", c.event);
  gate.send("onClick", c.event);
  expect(c.calls).toEqual([]);
  gate.send("onPointerMove", c.event);
  gate.send("onPointerDown", c.event);
  gate.send("onClick", c.event);
  expect(c.calls).toEqual(["move", "down", "click"]);
});

test("hover readiness is generation-scoped and retired by camera or canvas invalidation", () => {
  const c = canvas();
  let pending = true;
  const gate = ingress(c.manager, () => pending, () => {});
  gate.send("onPointerMove", c.event);
  const stale = gate.token();
  gate.invalidate();
  pending = false;
  gate.ready(stale, c.event);
  expect(c.calls).toEqual([]);
  pending = true;
  gate.send("onPointerMove", c.event);
  const live = gate.token();
  pending = false;
  gate.ready(live, c.event);
  expect(c.calls).toEqual(["move"]);
  gate.send("onPointerLeave", c.event);
  gate.ready(live, c.event);
  expect(c.calls).toEqual(["move"]);
});

test("pending ingress withholds actual R3F missed-click clearing", () => {
  const c = canvas();
  c.state.internal.interaction = [];
  c.manager.handlers!.onPointerDown(c.event as never);
  c.manager.handlers!.onClick(c.event as never);
  expect(c.calls).toEqual(["miss"]);
  c.calls.length = 0;
  let pending = true;
  const gate = ingress(c.manager, () => pending, () => {});
  gate.send("onPointerDown", c.event);
  gate.send("onPointerUp", c.event);
  gate.send("onClick", c.event);
  expect(c.calls).toEqual([]);
  pending = false;
  gate.send("onPointerDown", c.event);
  gate.send("onClick", c.event);
  expect(c.calls).toEqual(["miss"]);
});

test("a fresh press can start when a cancelled gesture generated no click", () => {
  const c = canvas();
  let pending = true;
  const gate = ingress(c.manager, () => pending, () => {});
  gate.send("onPointerDown", c.event);
  gate.send("onPointerCancel", c.event);
  pending = false;
  expect(c.calls).toEqual([]);
  gate.send("onPointerDown", c.event);
  gate.send("onClick", c.event);
  expect(c.calls).toEqual(["down", "click"]);
});
