import { expect, test } from "bun:test";
import { events } from "@react-three/fiber";
import { Box3, Matrix4, Mesh, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { pendingSurfacePreflight, type Surface } from "./pending-surface-preflight.ts";
import { ingress } from "./pending-ingress.ts";

function setup() {
  const calls: string[] = [];
  const camera = new PerspectiveCamera(60, 1, 0.1, 100);
  camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  const raycaster = new Raycaster();
  const state: any = { camera, raycaster, pointer: new Vector2(), size: { width: 100, height: 100 }, internal: { interaction: [], hovered: new Map(), capturedMap: new Map(), initialClick: [0, 0], initialHits: [], lastEvent: { current: null } }, onPointerMissed: () => calls.push("miss") };
  const store: any = { getState: () => state, setState: (update: any) => Object.assign(state, typeof update === "function" ? update(state) : update) };
  const manager = events(store); state.events = manager;
  const rear = new Mesh();
  rear.raycast = (ray, hits) => hits.push({ distance: 5, point: ray.ray.at(5, new Vector3()), object: rear });
  (rear as any).__r3f = { root: store, eventCount: 3, handlers: { onPointerDown: () => calls.push("down"), onClick: () => calls.push("click"), onPointerMove: () => calls.push("move") } };
  state.internal.interaction = [rear];
  let pending = true, current = true;
  const surface: Surface = { bounds: new Box3(new Vector3(-1, -1, -3), new Vector3(1, 1, -2)), matrixWorld: new Matrix4(), pending: () => pending, current: () => current };
  const test = (x = 50, y = 50) => pendingSurfacePreflight([surface], camera, x, y, 100, 100, 0.1, 100);
  const target = { setPointerCapture() {}, releasePointerCapture() {} };
  const event = { pointerId: 7, offsetX: 50, offsetY: 50, target, buttons: 0 };
  return { calls, camera, state, manager, surface, test, event, setPending: (value: boolean) => pending = value, setCurrent: (value: boolean) => current = value };
}

test("actual camera ray finds cached front bounds without running the rear scene raycast", () => {
  const c = setup();
  expect(c.test()).toBeCloseTo(2);
  expect(c.test(0, 0)).toBeNull();
  c.surface.matrixWorld.makeTranslation(0, 0, 2.5);
  expect(c.test()).toBe(0.1);
  c.setCurrent(false);
  expect(c.test(0, 0)).toBe(0.1);
});

test("real R3F ingress is withheld while a real pending front box is under the pointer", () => {
  const c = setup();
  const gate = ingress(c.manager, () => c.test() !== null, () => {});
  gate.send("onPointerMove", c.event); gate.send("onPointerDown", c.event); gate.send("onPointerUp", c.event); gate.send("onClick", c.event);
  expect(c.calls).toEqual([]);
  c.setPending(false);
  gate.send("onPointerMove", c.event); gate.send("onPointerDown", c.event); gate.send("onClick", c.event);
  expect(c.calls).toEqual(["move", "down", "click"]);
});

test("off-ray cached bounds preserve normal R3F events", () => {
  const c = setup();
  c.surface.matrixWorld.makeTranslation(100, 0, 0);
  expect(c.test()).toBeNull();
  c.manager.handlers!.onPointerDown(c.event as never);
  c.manager.handlers!.onClick(c.event as never);
  expect(c.calls).toEqual(["down", "click"]);
});

test("nonfinite camera ray fails closed while an index is pending", () => {
  const c = setup();
  c.camera.matrixWorld.elements[12] = Number.NaN;
  expect(c.test(0, 0)).toBe(0.1);
});
