import { test, expect } from "bun:test";
import { readRun, complete, solvedWorld, emptyWorld, toolActive } from "./wfc-wgpu-smoke-model.ts";
import { timeTravelScenarioV1 } from "./wfc-wgpu-smoke.ts";

const node = (key: string, label: string, valueText: string | null = null) => ({ key, label, valueText, window: "wfc-graph", valueNow: null, valueMax: null, disabled: false, selected: null });
const scene = () => ({ windowId: "wfc-3d-preview", surfaces: [{ surfaceId: "wfc-3d-preview", paneId: "wfc.3d.preview", rect: [0, 0, 500, 300], meshes: [{ id: "tile:a", positions: 24, indices: 36 }], instances: [0, 1, 2].map(index => ({ id: "slot:" + index, meshId: "tile:a" })) }] });

test("public mirror status requires actual finalized three-of-three", () => {
  const nodes = [node("panel/framework.toolRun.1.status", "Finalized · Complete"), node("panel/framework.toolRun.1.progress", "", "3 of 3")];
  expect(complete(readRun(nodes))).toBe(true);
  expect(complete(readRun([node(nodes[0]!.key, "Aborted"), nodes[1]!]))).toBe(false);
  expect(complete(readRun([nodes[0]!, node(nodes[1]!.key, "", "2 of 3")]))).toBe(false);
  expect(complete(readRun([nodes[0]!]))).toBe(false);
  expect(complete(readRun([node(nodes[0]!.key, "Abgeschlossen · Fertig"), node(nodes[1]!.key, "", "3 von 3")]))).toBe(true);
  expect(complete(readRun([nodes[0]!, node(nodes[1]!.key, "", "Complete (10/10): 3 of 3 steps (100 %)")]))).toBe(true);
  expect(complete(readRun([nodes[0]!, node(nodes[1]!.key, "", "Complete (10/10): 2 of 3 steps (66 %)")]))).toBe(false);
});

test("only the exact preview with three distinct drawn solved instances passes", () => {
  expect(solvedWorld(scene())).toBe(true);
  const empty = scene(); empty.surfaces[0]!.instances = []; expect(solvedWorld(empty)).toBe(false); expect(emptyWorld(empty)).toBe(true); expect(emptyWorld(scene())).toBe(false);
  const duplicate = scene(); duplicate.surfaces[0]!.instances[2]!.id = duplicate.surfaces[0]!.instances[1]!.id; expect(solvedWorld(duplicate)).toBe(false);
  const wrong = scene(); wrong.windowId = "other"; expect(solvedWorld(wrong)).toBe(false);
  const wrongPane = scene(); wrongPane.surfaces[0]!.paneId = "other"; expect(solvedWorld(wrongPane)).toBe(false); expect(emptyWorld({ ...wrongPane, surfaces: [{ ...wrongPane.surfaces[0]!, instances: [] }] })).toBe(false);
  const broken = scene(); broken.surfaces[0]!.meshes[0]!.indices = 0; expect(solvedWorld(broken)).toBe(false);
  const invisible = scene(); invisible.surfaces[0]!.rect[2] = 0; expect(solvedWorld(invisible)).toBe(false);
});

test("scenario registers one WGPU journey", () => {
  expect(timeTravelScenarioV1.variant).toBe("wfc3d");
  expect(timeTravelScenarioV1.stepNumbers).toEqual([104]);
});

test("Fill is active only when its public pressed or selected state is true", () => {
  expect(toolActive({ pressed: "true", selected: null })).toBe(true);
  expect(toolActive({ pressed: null, selected: "true" })).toBe(true);
  expect(toolActive({ pressed: "false", selected: null })).toBe(false);
  expect(toolActive(null)).toBe(false);
});
