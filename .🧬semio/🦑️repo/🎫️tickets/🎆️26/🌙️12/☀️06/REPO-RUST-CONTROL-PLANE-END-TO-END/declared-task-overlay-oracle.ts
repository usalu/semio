import {deepStrictEqual} from "node:assert";
import {join} from "node:path";
import {Database} from "bun:sqlite";

const build = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const fixture = await Bun.file(join(build, "🕸️graph/🔍️projection/🧪️tests/declared-task-overlay.json")).json();
const {neutralBuildTargetV1, readBuildGraphV1} = await import(join(build, "🕸️graph/📜️contract/🟦️.ts"));
const {buildDryRunPlanV1, planBuildTasksV1} = await import(join(build, "🧮️task-model/🟦️.ts"));
const projects = Object.fromEntries(fixture.registry.owners.map(({name, root}) => [
  name, {name, root, namedInputs: {}, targets: Object.fromEntries(Object.entries(fixture.declarations[name].targets).map(
    ([key, target]) => [key, neutralBuildTargetV1(target, `${name}:${key}`)],
  ))},
]));
const graph = readBuildGraphV1({version: 1, projects, dependencies: []});
const sqlite = new Database(":memory:");
const first = "app:package:release";
const rows = Object.entries(fixture.declarations).flatMap(([name, project]) =>
  Object.entries(project.targets).flatMap(([key, target]) => (target.dependsOn ?? []).map(
    dep => [`${name}:${key}:release`, `${dep.includes(":") ? dep : name + ":" + dep}:release`],
  )),
);
try {
  const close = sqlite.query(`
    WITH RECURSIVE edges(owner, dependency) AS (
      SELECT json_extract(value, '$[0]'), json_extract(value, '$[1]') FROM json_each(?1)
    ), tasks(id) AS (
      VALUES (?2) UNION SELECT dependency FROM edges JOIN tasks ON owner = id
    ) SELECT id FROM tasks ORDER BY id`);
  for (const test of fixture.cases.filter(row => row.edges)) {
    const direct = test.name === "direct";
    const output = buildDryRunPlanV1(planBuildTasksV1(graph, {tasks: [first], authority: "release", excludeDependencies: direct}));
    deepStrictEqual(Object.keys(output.tasks.tasks).sort(), test.taskIds.toSorted());
    const edges = Object.entries(output.tasks.dependencies).flatMap(([task, dependencies]) => dependencies.map(dep => [task, dep]));
    deepStrictEqual(edges.toSorted(), test.edges.toSorted());
    deepStrictEqual(output.selected, [first]);
    deepStrictEqual(output.tasks.roots.toSorted(), test.roots.toSorted());
    deepStrictEqual(close.all(JSON.stringify(direct ? [] : rows), first).map(row => row.id), test.taskIds.toSorted());
  }
  console.log("Semio and SQLite reproduced the declared closure and direct selection.");
} finally {
  sqlite.close();
}
