import { expect, test } from "bun:test";
import { planPluginGroup } from "../group-plan.ts";
import cases from "./🔣️group-plan.json";

for (const row of cases) test(row.name, () => {
  const entries = row.entries.map(([id, dependencies]) => ({ pluginId: id as string, moduleUrl: "", dependencies: (dependencies as string[]).map(pluginId => ({ pluginId })) }));
  const run = () => planPluginGroup(entries, row.selected, new Set(row.active), new Set(row.protected));
  if (row.error) expect(run).toThrow();
  else expect(run()).toEqual({ load: row.load, unload: row.unload, blocked: row.blocked });
});

test("the neutral dependency cases agree with graphlib", () => {
  const graphlib = require("graphlib") as { Graph: new () => { setNode(id: string): void; setEdge(from: string, to: string): void }; alg: { isAcyclic(graph: unknown): boolean; topsort(graph: unknown): string[] } };
  for (const row of cases) {
    const graph = new graphlib.Graph(), names = new Set(row.entries.map(([id]) => id as string));
    for (const [id] of row.entries) graph.setNode(id as string);
    let missing = false;
    for (const [id, dependencies] of row.entries) for (const dependency of dependencies as string[]) {
      if (!names.has(dependency)) missing = true;
      else graph.setEdge(dependency, id as string);
    }
    expect(missing || !graphlib.alg.isAcyclic(graph), row.name).toBe(Boolean(row.error));
    if (!missing && graphlib.alg.isAcyclic(graph) && row.load?.length === names.size) expect(graphlib.alg.topsort(graph)).toEqual(row.load);
  }
});
