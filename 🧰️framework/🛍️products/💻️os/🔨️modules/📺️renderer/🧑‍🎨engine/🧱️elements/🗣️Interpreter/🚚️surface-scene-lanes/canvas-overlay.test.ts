import { expect, test } from "bun:test";
import { CANVAS2D_SCENE_LANES } from "@semio-tech/framework";
import { surfaceLaneTexts, surfaceSceneLaneCache } from "./🟦️.ts";

const key = "framework.scene.canvas2d.overlayLayers";
const state = (wire: string) => {
  const nodes = new Map<number, unknown>([
    [1, { id: 1, key: "surface", component: { type: "surface" }, children: [2] }],
    [2, { id: 2, key, component: { type: "container" }, children: [3] }],
    [3, { id: 3, key: "leaf", component: { type: "text", value: wire }, children: [] }],
  ]);
  return { nodes };
};

test("canvas overlay arrives without a persisted manifest and a torn update keeps its complete payload", () => {
  surfaceSceneLaneCache.clear();
  const payload = '[{"label":"Grün"}]';
  const first = state(`${new TextEncoder().encode(payload).length}\n${payload}`);
  expect(surfaceLaneTexts(first.nodes.get(1) as never, first as never, [], CANVAS2D_SCENE_LANES).get(key)).toBe(payload);
  const torn = state("99\n[{");
  expect(surfaceLaneTexts(torn.nodes.get(1) as never, torn as never, [], CANVAS2D_SCENE_LANES).get(key)).toBe(payload);
  surfaceSceneLaneCache.clear();
  expect(surfaceLaneTexts(torn.nodes.get(1) as never, torn as never, [], CANVAS2D_SCENE_LANES).has(key)).toBe(false);
  torn.nodes.set(2, { id: 2, key: "framework.scene.canvas2d.layers", component: { type: "container" }, children: [3] });
  expect(surfaceLaneTexts(torn.nodes.get(1) as never, torn as never, [], CANVAS2D_SCENE_LANES).size).toBe(0);
});
