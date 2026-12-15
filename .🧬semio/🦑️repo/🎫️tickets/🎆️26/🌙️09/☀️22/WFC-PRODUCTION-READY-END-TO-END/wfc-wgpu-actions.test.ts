import { test, expect, mock } from "bun:test";
const actions: string[] = [];
const results: { name: string; ok: boolean }[] = [];
let phase = 0;
let framesRead = 0;
let panelOpen = false;
let armed = false;
const node = (key: string, label = "", extra = {}) => ({ key, label, window: "wfc-graph", valueText: null, valueNow: null, valueMax: null, disabled: false, selected: null, ...extra });
const world = { windowId: "wfc-3d-preview", surfaces: [{ surfaceId: "wfc-3d-preview", paneId: "wfc.3d.preview", rect: [0, 0, 500, 300], meshes: [{ id: "tile:a", positions: 24, indices: 36 }], instances: [0,1,2].map(n => ({ id: "slot:" + n, meshId: "tile:a" })) }] };
mock.module("@semio-tech/framework-time-travel-ts/testing/state", () => ({
  renderer: "wgpu",
  OUT: import.meta.dir + "/🗑️generated",
  stamp: "fixture",
  currentLocale: "en",
  page: { evaluate: async (_fn: unknown, name: string) => {
    if (name === "dumpMeshStats") {
      const current = phase === 0 ? { ...world, surfaces: [{ ...world.surfaces[0], instances: [] }] } : world;
      return JSON.stringify(current);
    }
    const sceneInstances = framesRead++ === 0 ? 0 : 3;
    return JSON.stringify({ windowId: "wfc-3d-preview", scenePasses: 1, sceneDraws: 1, sceneInstances });
  } },
}));
mock.module("@semio-tech/framework-time-travel-ts/testing/report", () => ({ verdict: (name: string, ok: boolean) => { results.push({ name, ok }); return ok; }, note: () => {} }));
mock.module("@semio-tech/framework-time-travel-ts/testing/page", () => ({ waitUntil: async (read: () => Promise<unknown>, accept: (v: any) => boolean) => { for (let i=0; i<10; i++) { const value = await read(); if (accept(value)) return { ok: true, value }; } return { ok: false, value: null }; } }));
mock.module("@semio-tech/framework-time-travel-ts/testing/wgpu-mirror", () => ({
  mirror: async () => [
    node("tool.fill", "Fill", { pressed: "true" }),
    node("framework.panel.toolRun", "Tool Runs", { pressed: "true" }),
    ...(panelOpen && armed ? [node("framework.toolRun.ready.toolRunStart")] : []),
    ...(phase ? [
      node("framework.toolRun.1.status", phase === 1 ? "Complete, ready to finalize" : "Finalized · Complete"),
      node("framework.toolRun.1.progress", "", { valueText: "Collapse (1/1): 3 of 3 slots (100 %)", valueNow: "3", valueMax: "3" }),
      node("framework.toolRun.1.toolRunFinalize"),
    ] : []),
  ],
  mirrorFind: (nodes: any[], key: string) => nodes.find(n => n.key === key || n.key.endsWith("." + key)),
  mirrorActivate: async (key: string) => {
    actions.push(key);
    if (key === "tool.fill") armed = true;
    if (key.endsWith("toolRunStart")) phase = 1;
    if (key.endsWith("toolRunFinalize")) phase = 2;
    return true;
  },
  wgpuPress: async (key: string) => {
    actions.push(key);
    if (key === "framework.panel.toolRun") panelOpen = !panelOpen;
    return "mirror:" + key;
  },
  chromeHits: async () => ({}),
}));
const { timeTravelScenarioV1 } = await import("./wfc-wgpu-smoke.ts");
test.each([["initially closed", false], ["already open", true]] as const)("public activation drives Fill with Tool Runs %s", async (_state, initiallyOpen) => {
  actions.length = 0;
  results.length = 0;
  phase = 0;
  framesRead = 0;
  panelOpen = initiallyOpen;
  armed = false;
  await timeTravelScenarioV1.steps[104]!({});
  expect(actions).toEqual([
    "wfc-graph",
    "tool.fill",
    ...(initiallyOpen ? [] : ["framework.panel.toolRun"]),
    "framework.toolRun.ready.toolRunStart",
    "framework.toolRun.1.toolRunFinalize",
  ]);
  expect(results.map(result => result.name)).toContain("wfc3d.wgpu.finalized-3-of-3");
  expect(results.map(result => result.name)).toContain("wfc3d.wgpu.solved-world");
  expect(results.every(result => result.ok)).toBe(true);
  expect(framesRead).toBe(2);
});
