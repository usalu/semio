import assert from "node:assert/strict";
import { dirname } from "node:path/posix";
import { Database } from "bun:sqlite";
import contract from "./repo-go-executable-ownership.json";
import { graphLawEdgesV1, graphLawsV1, type GraphLawProjectV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

const paths = [
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🐹️go/📋️project.json",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/⌨️cli/📦️packages/🟦️typescript/📋️project.json",
];
const projects: GraphLawProjectV1[] = await Promise.all(paths.map(async manifest => ({
  ...await Bun.file(new URL("../../../../../../../" + manifest, import.meta.url)).json(),
  manifest,
  root: dirname(manifest),
})));
const world = { projects, namedInputs: {}, dependencies: [], files: paths, ignored: [], recipes: [], scripts: {} };
const report = await graphLawsV1(world);
using reference = new Database(":memory:");
reference.exec("CREATE TABLE outputs (target TEXT, path TEXT); CREATE TABLE edges (source TEXT, target TEXT)");
for (const project of projects) {
  for (const [name, target] of Object.entries(project.targets)) {
    const id = project.name + ":" + name;
    for (const output of target.outputs ?? []) reference.run("INSERT INTO outputs VALUES (?, ?)", [id, output]);
    for (const edge of target.dependsOn ?? []) {
      if (typeof edge === "string" && !edge.startsWith("^")) {
        reference.run("INSERT INTO edges VALUES (?, ?)", [id, edge.includes(":") ? edge : project.name + ":" + edge]);
      }
    }
  }
}
const writers = reference.query<{ target: string }, [string]>("SELECT target FROM outputs WHERE path = ? ORDER BY target").all(contract.output).map(row => row.target);
const sqlOrder = reference.query<{ target: string }, [string]>(`
  WITH RECURSIVE reach(target) AS (
    SELECT target FROM edges WHERE source = ?
    UNION
    SELECT edges.target FROM edges JOIN reach ON edges.source = reach.target
  )
  SELECT target FROM reach ORDER BY target
`).all(contract.entry).map(row => row.target);
const duplicate = report.findings.filter(row => row.code === "output-overlaps-output");
console.log(JSON.stringify({ writers, sqlOrder, duplicate: duplicate.map(row => ({ first: row.subject, second: row.other })) }));
assert.deepEqual(writers, [contract.owner]);
assert.deepEqual(duplicate, []);
assert.deepEqual(sqlOrder, [contract.owner, contract.generate].sort());
const actual = graphLawEdgesV1(world).filter(row => row.kind === "dependsOn").map(row => [row.from, row.to]);
assert(actual.some(([from, to]) => from === contract.entry && to === contract.owner));
assert(actual.some(([from, to]) => from === contract.owner && to === contract.generate));
assert.equal(report.findings.filter(row => row.law === "cycle").length, 0);
