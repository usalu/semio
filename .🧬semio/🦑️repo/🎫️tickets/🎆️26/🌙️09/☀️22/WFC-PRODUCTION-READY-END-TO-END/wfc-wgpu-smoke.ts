/** 🧊️ Public WGPU Graph3D Fill smoke for the exact staged WFC module. */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework-time-travel-ts/testing/scenario";
import { renderer, page, OUT, stamp, currentLocale } from "@semio-tech/framework-time-travel-ts/testing/state";
import { verdict, note } from "@semio-tech/framework-time-travel-ts/testing/report";
import { waitUntil } from "@semio-tech/framework-time-travel-ts/testing/page";
import { mirror, mirrorFind, mirrorActivate, wgpuPress, chromeHits } from "@semio-tech/framework-time-travel-ts/testing/wgpu-mirror";
import { readRun, complete, solvedWorld, emptyWorld, toolActive } from "./wfc-wgpu-smoke-model.ts";

async function dump(kind: "dumpMeshStats" | "dumpFrameStats" | "dumpStructure"): Promise<unknown> {
  const raw = await page.evaluate(async (name) => {
    const api = (window as unknown as { semioWgpuIntrospection?: Record<string, (windowId: string) => Promise<string>> }).semioWgpuIntrospection;
    return await api?.[name]?.("wfc-3d-preview") ?? "";
  }, kind);
  try { return JSON.parse(raw); } catch { return null; }
}

async function run(): Promise<void> {
  const before = await waitUntil(() => dump("dumpMeshStats"), emptyWorld, 15000, 250);
  if (!verdict("wfc3d.wgpu.empty-world", before.ok, { before: before.value })) return;
  const graph = await wgpuPress("wfc-graph");
  if (!verdict("wfc3d.wgpu.author-window", graph !== null, { graph, chrome: await chromeHits() })) return;
  let tool = mirrorFind(await mirror(), "tool.fill");
  if (!tool) { await wgpuPress("framework.category.tool"); tool = (await waitUntil(async () => mirrorFind(await mirror(), "tool.fill") ?? null, Boolean, 8000, 100)).value ?? undefined; }
  if (!verdict("wfc3d.wgpu.fill-present", !!tool && !tool.disabled, { tool })) return;
  const activated = tool && await mirrorActivate(tool.key, tool.window);
  if (!verdict("wfc3d.wgpu.fill-activated", !!activated, { tool, activated })) return;
  const selected = await waitUntil(async () => mirrorFind(await mirror(), "tool.fill") ?? null, toolActive, 8000, 100);
  if (!verdict("wfc3d.wgpu.fill-selected", selected.ok, { tool: selected.value })) return;
  const beforePanel = await mirror();
  const initialReady = mirrorFind(beforePanel, "framework.toolRun.ready.toolRunStart");
  let panelPress: string | null = null;
  if (!initialReady) {
    panelPress = await wgpuPress("framework.panel.toolRun");
  }
  const afterPanel = await mirror();
  const ready = await waitUntil(async () => mirrorFind(await mirror(), "framework.toolRun.ready.toolRunStart") ?? null, node => !!node && !node.disabled, 8000, 100);
  if (!ready.ok) {
    const diagnostic = { panelPress, beforePanel, afterPanel, atTimeout: await mirror(), chrome: await chromeHits(), structure: await dump("dumpStructure") };
    const path = join(OUT, `wgpu-start-${stamp}-${currentLocale}.json`);
    writeFileSync(path, JSON.stringify(diagnostic, null, 2));
    note("wfc3d.wgpu.start-diagnostic", { path, panelPress });
  }
  if (!verdict("wfc3d.wgpu.start-available", ready.ok, { ready: ready.value })) return;
  const previous = readRun(await mirror());
  const start = ready.value && await mirrorActivate(ready.value.key, ready.value.window);
  const began = await waitUntil(async () => readRun(await mirror()), run => !!run && run.scope !== previous?.scope, 15000, 100);
  if (!verdict("wfc3d.wgpu.fill-starts", !!start && began.ok, { before: previous, run: began.value })) return;
  const scope = began.value!.scope;
  let finalizeSent = false;
  const finished = await waitUntil(async () => {
    const nodes = await mirror();
    const current = readRun(nodes);
    if (current?.scope === scope && /^(Complete, ready to finalize|Fertig, bereit zum Abschließen)/u.test(current.status) && !finalizeSent) {
      const button = mirrorFind(nodes, scope + ".toolRunFinalize");
      if (button && !button.disabled) finalizeSent = await mirrorActivate(button.key, button.window);
    }
    return current;
  }, run => !!run && run.scope === scope && /^(Finalized|Abgeschlossen|Aborted|Abgebrochen|Faulted|Failed|Fehlgeschlagen)/u.test(run.status), 120000, 100);
  if (!verdict("wfc3d.wgpu.finalized-3-of-3", finished.ok && complete(finished.value), { run: finished.value, finalizeSent })) return;
  const world = await waitUntil(() => dump("dumpMeshStats"), solvedWorld, 30000, 250);
  const frame = await waitUntil(async () => await dump("dumpFrameStats") as { windowId?: string; scenePasses?: number; sceneDraws?: number; sceneInstances?: number } | null, value => value?.windowId === "wfc-3d-preview" && (value.scenePasses ?? 0) > 0 && (value.sceneDraws ?? 0) > 0 && (value.sceneInstances ?? 0) >= 3, 30000, 250);
  verdict("wfc3d.wgpu.solved-world", world.ok && frame.ok, { before: before.value, after: world.value, frame: frame.value });
  note("wfc3d.wgpu.chrome", await chromeHits());
}

export const timeTravelScenarioV1: TimeTravelScenarioV1 = {
  variant: "wfc3d", defaultServes: { react: "http://127.0.0.1:6045/", wgpu: "http://127.0.0.1:6145/" },
  bootWindowPrefix: "wfc-graph", editorNumbers: [], paletteQuery: { en: "WFC", de: "WFC" },
  stepNumbers: [104], order: [104], steps: { 104: run }, context: () => ({}),
  prepare: async () => renderer === "wgpu" ? null : { name: "wfc3d.wgpu.renderer-required", prerequisite: "WGPU accessibility and World3D frame introspection", exempt: [] },
  beforeStep: async () => {}, afterSteps: async () => {},
  diagnostics: async () => ({ chrome: await chromeHits(), structure: await dump("dumpStructure"), frame: await dump("dumpFrameStats"), world: await dump("dumpMeshStats"), mirror: await mirror() }),
  exploreInventory: async () => ({ chrome: await chromeHits(), mirror: await mirror(), structure: await dump("dumpStructure") }),
};
