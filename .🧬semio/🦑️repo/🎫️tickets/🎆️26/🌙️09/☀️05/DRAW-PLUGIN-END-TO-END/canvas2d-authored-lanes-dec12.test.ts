/** 🖼️ Runs the authored Canvas2d lane carrier laws in the managed Bun test fallback. */
import { expect, it } from "bun:test";
import { resolve } from "node:path";
import { CANVAS2D_SCENE_LANES, WORLD3D_SCENE_LANES, canvas2dSceneFromLanes } from "@semio-tech/framework";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const interpreter = resolve(root, "🗣️Interpreter");
const { UiDocumentStore } = await import(resolve(root, "📃️UiDocumentStore/🟦️.tsx"));
const { surfaceLaneTexts, surfaceSceneLaneCache, utf8ByteLength } = await import(resolve(interpreter, "🚚️surface-scene-lanes/🟦️.ts"));
const { registerTests1 } = await import(resolve(interpreter, "🧪️tests/🚚️surface-scene-lanes/🟦️.tsx"));

const selected = new Set([
  "mirrors the language-neutral canvas-2d lane declaration and walks the tool run trace lane back",
  "admits only matching layer and source text for a raster scene",
]);
const register = (name: string, test: () => void) => {
  if (selected.delete(name)) it(name, test);
};
await registerTests1({
  expect,
  it: register,
  describe: (_name: string, registerGroup: () => void) => registerGroup(),
}, {
  CANVAS2D_SCENE_LANES,
  UiDocumentStore,
  canvas2dSceneFromLanes,
  surfaceSceneLaneCache,
  utf8ByteLength,
  canvas2dSurfaceLaneTexts: (record: unknown, state: unknown, declared: unknown) =>
    surfaceLaneTexts(record, state, declared, CANVAS2D_SCENE_LANES),
  world3dSurfaceLaneTexts: (record: unknown, state: unknown, declared: unknown) =>
    surfaceLaneTexts(record, state, declared, WORLD3D_SCENE_LANES),
}, { url: import.meta.url });
if (selected.size) throw Error(`The authored tests were not registered: ${Array.from(selected).join(", ")}`);
