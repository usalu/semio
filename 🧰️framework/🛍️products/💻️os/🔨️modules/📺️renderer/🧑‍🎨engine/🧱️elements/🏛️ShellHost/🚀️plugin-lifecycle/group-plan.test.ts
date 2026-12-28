import { expect, test } from "bun:test";
import { Graph, alg } from "graphlib";
import type { PluginRegistryEntry } from "@semio-tech/framework";
import cases from "./group-plan.cases.json";
import { planPluginGroupLoad, planPluginGroupUnload, planPluginGroupReplacement } from "./group-plan.ts";

for (const row of cases) {
  test(row.name, () => {
    const entries = row.entries.map((entry): PluginRegistryEntry => ({
      pluginId: entry.pluginId,
      moduleUrl: "",
      dependencies: entry.dependencies?.map(edge => ({
        pluginId: edge.pluginId,
        ...(edge.activation === "on-demand" ? { activation: "on-demand" as const } : {}),
      })),
    }));
    const active = new Set(row.active);
    const admission = planPluginGroupLoad(entries, row.selected, active, row.reload);
    expect(admission.load).toEqual(row.expected.load);
    expect(admission.blocked).toEqual(row.error && !row.unloadAfterLoadRefused ? row.selected : []);
    if (!row.error || row.unloadAfterLoadRefused) {
      expect(planPluginGroupUnload(entries, row.selected, active, new Set(row.protected))).toEqual({ unload: row.expected.unload, blocked: row.expected.blocked });
    }
  });
}

test("agrees with graphlib on dependency order", () => {
  const graph = new Graph().setNode("a").setNode("b").setEdge("b", "a");
  const entries = [{ pluginId: "a", moduleUrl: "", dependencies: [{ pluginId: "b" }] }, { pluginId: "b", moduleUrl: "" }];
  expect(planPluginGroupLoad(entries, ["a"], new Set()).load).toEqual(alg.topsort(graph));
});

test("replacement claims only dependencies of requested roots", () => {
  const active = [{ pluginId: "old" }];
  const staged = [{ pluginId: "root", dependencies: [{ pluginId: "dep" }] }, { pluginId: "dep" }, { pluginId: "unrelated" }];
  const plan = planPluginGroupReplacement(active, staged, new Set(["root"]), new Set());
  expect(plan?.candidates.map(node => node.pluginId)).toEqual(["root", "dep"]);
});

test("failed resident replacement retains its linked owner but leaves independent roots eligible", () => {
  const active = [{ pluginId: "root", dependencies: [{ pluginId: "dep" }] }, { pluginId: "dep" }, { pluginId: "other" }];
  const staged = active.map(node => ({ ...node }));
  const plan = planPluginGroupReplacement(active, staged, new Set(["root", "dep", "other"]), new Set(["dep"]));
  expect([...plan!.blocked].sort()).toEqual(["dep", "root"]);
  expect(plan!.candidates.map(node => node.pluginId)).toEqual(["other"]);
});
