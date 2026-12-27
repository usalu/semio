import { expect, test } from "bun:test";
import { Graph, alg } from "graphlib";
import type { PluginRegistryEntry } from "@semio-tech/framework";
import cases from "./group-plan.cases.json";
import { planPluginGroupLoad, planPluginGroupUnload } from "./group-plan.ts";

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
    const load = () => planPluginGroupLoad(entries, row.selected, active, row.reload);
    if (row.error) expect(load).toThrow();
    else expect(load()).toEqual(row.expected.load);
    if (!row.error || row.unloadAfterLoadRefused) {
      expect(planPluginGroupUnload(entries, row.selected, active, new Set(row.protected))).toEqual({ unload: row.expected.unload, blocked: row.expected.blocked });
    }
  });
}

test("agrees with graphlib on dependency order", () => {
  const graph = new Graph().setNode("a").setNode("b").setEdge("b", "a");
  const entries = [{ pluginId: "a", moduleUrl: "", dependencies: [{ pluginId: "b" }] }, { pluginId: "b", moduleUrl: "" }];
  expect(planPluginGroupLoad(entries, ["a"], new Set())).toEqual(alg.topsort(graph));
});
