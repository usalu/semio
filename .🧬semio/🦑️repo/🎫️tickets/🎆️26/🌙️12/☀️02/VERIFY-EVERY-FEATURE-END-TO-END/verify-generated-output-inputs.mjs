import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { graphLawEdgesV1, narrowOutputsLawV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";
import { sourceOpacityGoProjectionV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🏠️workspace/🙈️source-opacity/🟦️.ts";
import fixtures from "./generated-output-inputs.json";

const root = new URL("../../../../../../../", import.meta.url);
const workspace = await Bun.file(new URL("nx.json", root)).json();
const sql = new Database(":memory:");
const included = sql.query(`
  SELECT EXISTS(SELECT 1 FROM json_each($patterns) WHERE value NOT LIKE '!%' AND $path GLOB value)
     AND NOT EXISTS(SELECT 1 FROM json_each($patterns) WHERE value LIKE '!%' AND $path GLOB substr(value, 2)) AS included
`);
const normalize = (pattern, root) => pattern.replace("{workspaceRoot}/", "").replace("{projectRoot}", root).replaceAll("/**/*", "/*");
const failures = [];

for (const fixture of fixtures) {
  const project = await Bun.file(new URL(fixture.project, root)).json();
  project.root ??= fixture.project.slice(0, fixture.project.lastIndexOf("/"));
  project.manifest = fixture.project;
  const writer = project.targets[fixture.writer];
  const consumer = project.targets[fixture.consumer];
  assert.ok(writer && consumer, JSON.stringify(fixture));
  const output = normalize(writer.outputs[0], project.root);
  const world = {
    projects: [{ ...project, targets: { [fixture.writer]: writer, [fixture.consumer]: consumer } }],
    namedInputs: workspace.namedInputs,
    dependencies: [],
    files: [output],
    ignored: [],
    recipes: [],
    scripts: {},
  };
  const selfInput = narrowOutputsLawV1(world).some(row => row.code === "output-feeds-own-input");
  const outputEdge = graphLawEdgesV1(world).some(row => row.from === project.name + ":" + fixture.consumer
    && row.to === project.name + ":" + fixture.writer && row.kind === "output-feeds-input");
  const patterns = (inputs, visited = []) => inputs.flatMap(name => {
    if (typeof name !== "string" || visited.includes(name)) return [];
    if (name.includes("{")) return [normalize(name, project.root)];
    return patterns(project.namedInputs?.[name] ?? workspace.namedInputs[name] ?? [], [...visited, name]);
  });
  const check = (target, path) => Boolean(included.get({ $path: path, $patterns: JSON.stringify(patterns(target.inputs)) }).included);
  const observed = [selfInput, outputEdge, check(writer, output), check(consumer, output)];
  const expected = [false, true, false, true];
  if (fixture.writer === "generate-source-policy") {
    const issued = await Bun.file(new URL(output, root)).text();
    assert.equal(issued.replaceAll("\r\n", "\n"), sourceOpacityGoProjectionV1());
  }
  if (fixture.uncached) {
    observed.push(writer.cache);
    expected.push(false);
  }
  if (fixture.writer === "child-group-pins") {
    const pins = await Bun.file(new URL(output, root)).json();
    const sources = [...new Set([...pins.crates.flatMap(crate => [crate.manifest, ...crate.closure.map(row => row.path)]), ...pins.remaining.map(row => row.path)])];
    for (const [label, target] of [["writer", writer], ["consumer", consumer]]) {
      const missing = sources.filter(path => !check(target, path));
      if (missing.length) failures.push({ [label + " missing Rust mount inputs"]: missing.length });
    }
  }
  if (JSON.stringify(observed) !== JSON.stringify(expected)) failures.push({ writer: fixture.writer, observed, expected });
}
assert.deepEqual(failures, []);
console.log("Three real producer/consumer contracts checked through graph laws and independent SQLite glob matching.");
