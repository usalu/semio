import { expect, test } from "bun:test";
import { Graph, alg } from "graphlib";
import { planPluginGroupAction } from "./group-action.ts";
import { runGroupSteps } from "./group-steps.ts";
import cases from "./group-action.json";

for (const row of cases) test(row.action + " " + row.selected.join(",") + " with " + row.blocked.join(",") + " blocked", async () => {
  const entries = ["canvas", "geometry", "list"].map(pluginId => ({
    pluginId, moduleUrl: "", dependencies: pluginId === "canvas" ? [{ pluginId: "geometry" }] : [],
  }));
  const { action } = row;
  if (action !== "load" && action !== "unload" && action !== "reload") throw new Error(action);
  const plan = planPluginGroupAction(action, entries, row.selected, new Set(row.active), new Set(row.protected), new Set(row.suppressed));
  const refused = new Set<string>(row.refuse);
  const attempts: string[] = [];
  const result = await runGroupSteps(plan.ids, async id => {
    attempts.push(id);
    return refused.has(id) ? "refused" : "loaded";
  }, async () => {}, new AbortController().signal, () => {}, plan.prerequisites);
  const graph = new Graph().setNode("list");
  if (action === "unload") graph.setEdge("canvas", "geometry");
  else graph.setEdge("geometry", "canvas");
  const failed = new Set(row.refuse.flatMap(id => alg.preorder(graph, id)));
  expect(attempts.sort()).toEqual([...row.attempted].sort());
  expect(result.blocked ?? []).toEqual([...failed].sort());
  expect([...plan.blocked, ...(result.blocked ?? [])].sort()).toEqual(row.blocked);
});
