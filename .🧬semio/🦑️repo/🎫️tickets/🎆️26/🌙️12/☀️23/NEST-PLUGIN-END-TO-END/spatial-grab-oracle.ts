import { strict as assert } from "node:assert";
import { resolve } from "node:path";
import { mock } from "bun:test";
import { Group, Object3D, Quaternion, Vector3 } from "three";
const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
mock.module("@semio-tech/ui-react", () => ({ Group, Object3D, Quaternion, Vector3, gumballHandleKindToTransformMode: (handle: string) => handle.startsWith("move") ? "translate" : handle.startsWith("rotate") ? "rotate" : "scale" }));
mock.module("@semio-tech/framework/infinite/world/r3f", () => ({ worldProjectionGumballPlane: () => null }));
mock.module(resolve(root, "../⚛️react-port/🟦️.ts"), () => ({ useEffect: () => {}, useState: () => {} }));
mock.module(resolve(root, "🎨️mesh-render/🟦️.tsx"), () => ({ useThree: () => ({}) }));
const { worldGumballStep, WORLD_GUMBALL_IDLE } = await import(resolve(root, "🧮️gumball-math/🟦️.ts"));
const fixtures = ["🛠️gumball-grab-protocol.json", "🛠️gumball-cumulative-protocol.json"];
function compare(actual: any, expected: any): void {
  if (typeof expected === "number") { assert.ok(Math.abs(actual - expected) < 1e-9); return; }
  if (expected === null || typeof expected !== "object") { assert.deepEqual(actual, expected); return; }
  assert.deepEqual(Object.keys(actual).sort(), Object.keys(expected).sort());
  for (const key of Object.keys(expected)) compare(actual[key], expected[key]);
}
let count = 0;
for (const fixture of fixtures) for (const entry of (await Bun.file(resolve(root, "🧪️tests/🧫️fixtures", fixture)).json()).cases) {
  count++;
  let gesture = WORLD_GUMBALL_IDLE;
  for (const step of entry.steps) {
    const event = step.event.kind === "start" ? { ...step.event, live: entry.live, cumulative: entry.cumulative, grab: entry.grab, transformMode: entry.transformMode, targets: entry.targets } : step.event.kind === "release" ? { ...step.event, targets: entry.targets } : step.event;
    const result = worldGumballStep(gesture, event);
    compare(result.dispatch, step.dispatch);
    gesture = result.gesture;
  }
}
console.log(`Passed ${count} gumball protocol case(s)`);
