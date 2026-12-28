import { expect, test } from "bun:test";
import { Graph, alg } from "graphlib";
import { Database } from "bun:sqlite";
import suppressionCases from "./group-suppression.cases.json";
import Ajv from "ajv";
import schema from "./candidate-dependencies.schema.json";
import rows from "./candidate-dependencies.cases.json";
import lockstep from "../../../🧪️tests/🚪️program-retirement/🔁️lockstep.json";
import { PluginOperationSetV1 } from "../🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts";
import { admitsPluginCandidate, admitsPluginCandidates, hasRequiredPluginDependent, localPluginDependencyNodes, pluginPrerequisiteReserved, reservePluginPrerequisites, withPluginDependency, pluginSuppressionFor, acquiredPluginSourcesV1 } from "./candidate-dependencies.ts";

test("candidate admission vectors conform to their schema", () => {
  const validate = new Ajv().compile(schema);
  expect(validate(rows), JSON.stringify(validate.errors)).toBe(true);
});

for (const row of rows) test(row.name, () => expect(admitsPluginCandidate(row.candidate as never, row.active as never)).toBe(row.expected));

test("required dependency projection agrees with graphlib and excludes hub programs", () => {
  const graph = new Graph().setEdge("a", "b");
  const loaded = [{ handle: { pluginId: "a" }, manifest: { version: "1.0.0", dependencies: [{ pluginId: "b" }, { pluginId: "c", activation: "on-demand" }] } }, { handle: { pluginId: "hub" }, manifest: { version: "1.0.0" }, catalogModule: {} }];
  const nodes = localPluginDependencyNodes(loaded as never);
  expect(nodes.map(node => node.pluginId)).toEqual(["a"]);
  expect(hasRequiredPluginDependent(nodes, "b")).toBe(graph.inEdges("b")!.length > 0);
  expect(hasRequiredPluginDependent(nodes, "c")).toBe(false);
});

test("reservations protect transitive prerequisites and release independently", () => {
  const operations = new PluginOperationSetV1();
  const active = [{ pluginId: "b", dependencies: [{ pluginId: "c" }] }, { pluginId: "c" }];
  const candidate = { pluginId: "a", dependencies: [{ pluginId: "b" }] };
  const first = reservePluginPrerequisites(operations, candidate, active)!;
  const second = reservePluginPrerequisites(operations, candidate, active)!;
  expect(["b", "c"].every(id => pluginPrerequisiteReserved(operations, id))).toBe(true);
  first(); expect(pluginPrerequisiteReserved(operations, "b")).toBe(true);
  second(); expect(pluginPrerequisiteReserved(operations, "b")).toBe(false);
  operations.add("c"); expect(reservePluginPrerequisites(operations, candidate, active)).toBeNull();
  operations.clear(); expect(reservePluginPrerequisites(operations, candidate, active, new Set(["c"]))).toBeNull();
});

test("in-flight acquisition detects and clears dependency cycles", async () => {
  const operations = new PluginOperationSetV1();
  const graph = new Graph().setEdge("a", "b").setEdge("b", "a");
  expect(alg.isAcyclic(graph)).toBe(false);
  expect(await withPluginDependency(operations, "a", "b", () => withPluginDependency(operations, "b", "a", async () => true))).toBe(false);
  expect(await withPluginDependency(operations, "b", "a", async () => true)).toBe(true);
  await expect(withPluginDependency(operations, "a", "b", async () => { throw new Error("failed"); })).rejects.toThrow("failed");
  expect(await withPluginDependency(operations, "b", "a", async () => true)).toBe(true);
});

test("admits the complete lockstep graph but refuses either isolated replacement", () => {
  expect(admitsPluginCandidate(lockstep.proposed[0] as never, lockstep.current as never)).toBe(false);
  expect(admitsPluginCandidate(lockstep.proposed[1] as never, lockstep.current as never)).toBe(false);
  expect(admitsPluginCandidates(lockstep.proposed as never, lockstep.current as never)).toBe(true);
});

test("owned batch prerequisites stay reserved without treating own slots as competitors", () => {
  const operations = new PluginOperationSetV1(), owned = new Set(["a", "b"]);
  const a = operations.tryClaim("a")!, b = operations.tryClaim("b")!;
  const proposed = lockstep.proposed as never;
  const release = reservePluginPrerequisites(operations, lockstep.proposed[0] as never, proposed, undefined, owned);
  expect(release).not.toBeNull(); expect(pluginPrerequisiteReserved(operations, "b")).toBe(true);
  release!(); a.release(); b.release(); expect(operations.size).toBe(0);
});

test("group suppression keeps manual unloads outside the explicit selection", () => {
  const sqlite = new Database(":memory:");
  try {
    const oracle = sqlite.query<{ id: string }, [string, string, string]>(`
      select value id from json_each(?1)
      where value in (select value from json_each(?2))
        and (?3 = 'null' or value not in (select value from json_each(?3)))
      order by id
    `);
    for (const row of suppressionCases) {
      const suppression = pluginSuppressionFor(new Set(row.suppressed), {
        ...(row.selected === null ? {} : { selectedPluginIds: new Set(row.selected) }),
      });
      expect(row.visited.filter(id => suppression.has(id)).sort()).toEqual(row.blocked);
      const checked = oracle.all(JSON.stringify(row.visited), JSON.stringify(row.suppressed), JSON.stringify(row.selected));
      expect(checked.map(row => row.id)).toEqual(row.blocked);
    }
    const suppressed = new Set<string>();
    const gate = pluginSuppressionFor(suppressed, { selectedPluginIds: new Set(["office"]) });
    suppressed.add("video");
    expect(gate.has("video")).toBe(true);
    suppressed.delete("video");
    expect(gate.has("video")).toBe(false);
  } finally { sqlite.close(); }
});

test("acquired sources carry each candidate's URL, tags and build stamp over earlier ones", () => {
  const stage = (pluginId: string, rebuiltAt: number | undefined, tags?: readonly string[]) => ({ acquired: { moduleUrl: `/${pluginId}?v=${rebuiltAt}`, rebuiltAt }, handle: { pluginId, manifest: { tags } } });
  const earlier = acquiredPluginSourcesV1([stage("a", 1, ["office"])]);
  const sources = acquiredPluginSourcesV1([stage("b", undefined)], earlier);
  expect([...sources]).toEqual([["a", { moduleUrl: "/a?v=1", tags: ["office"], sourceRebuiltAt: 1 }], ["b", { moduleUrl: "/b?v=undefined", tags: [] }]]);
  expect(earlier.has("b")).toBe(false);
});
