import { deepStrictEqual } from "node:assert";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";

const build = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const graph = join(build, "🕸️graph");
await import(join(graph, "📥️inference/🟨️.mjs"));
const { targetPolicy, targetWithDefaults } = await import(join(graph, "📥️inference/🎯️target-policy/🟨️.mjs"));
const { targetBuildModes } = await import(join(build, "🎚️mode/🟨️.mjs"));
const { neutralBuildTargetV1 } = await import(join(graph, "📜️contract/🟦️.ts"));
const { planBuildTasksV1, buildDryRunPlanV1 } = await import(join(build, "🧮️task-model/🟦️.ts"));
const json = async (path: string) => JSON.parse(await readFile(path, "utf8"));
const fixture = await json(join(graph, "🔍️projection/🧪️tests/direct-script-overlay.json"));
const registry = await json("📋️build-owners.json");
const live = registry.owners.find((row: { name: string }) => row.name === fixture.declaration.name);
const physical = await json(live.manifest);
const db = new Database(":memory:");
const reference = db.query(`
  WITH task AS (SELECT ?1 AS owner, 'test' AS target, ?2 AS configuration, ?1 || ':test:' || ?2 AS id)
  SELECT json_object('tasks', json_object(
    'roots',json_array(id),
    'tasks',json_object(id,json_object('id',id,'target',json_object('project',owner,'target',target,'configuration',configuration))),
    'dependencies',json_object(id,json_array()),
    'continuousDependencies',json_object(id,json_array())), 'selected',json_array(id)) AS plan FROM task
`);
for (const [declaration, root] of [[fixture.declaration, fixture.registry.owners[0].root], [physical, live.root]]) {
  const name = declaration.name;
  const source = targetWithDefaults(declaration.targets.test, root, true);
  const target = neutralBuildTargetV1(targetBuildModes("test", targetPolicy("test", source)), name + ":test");
  const document = { version: 1, projects: { [name]: { name, root, namedInputs: declaration.namedInputs, targets: {test: target} } }, dependencies: [] };
  for (const row of fixture.cases.filter((row: { mode?: string }) => row.mode)) {
    const peer = buildDryRunPlanV1(planBuildTasksV1(document, { tasks: [row.selection], authority: row.mode, excludeDependencies: true }));
    const sqlite = reference.get(name, row.mode) as { plan: string };
    deepStrictEqual(peer, fixture.expected[row.mode]);
    deepStrictEqual(JSON.parse(sqlite.plan), peer);
  }
  console.log(root + " matched portable Semio and SQLite plans");
}
db.close();
