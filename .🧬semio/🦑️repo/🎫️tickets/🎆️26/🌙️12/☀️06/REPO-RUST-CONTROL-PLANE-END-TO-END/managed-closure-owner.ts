import {deepStrictEqual, equal, ok, throws} from "node:assert";
import {join} from "node:path";
import {Database} from "bun:sqlite";

const build = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const fixture = await Bun.file(join(build, "🕸️graph/🔍️projection/🧪️tests/managed-closure-owner.json")).json();
const live = await Bun.file(join(build, "🕸️graph/🔍️projection/🧪️tests/live-fresh-closure-boundary.json")).json();
const owners = await Bun.file("📋️build-owners.json").json();
const {neutralBuildTargetV1} = await import(join(build, "🕸️graph/📜️contract/🟦️.ts"));
const {applyBuildGeneratedTaskDependenciesV1} = await import(join(build, "🕸️graph/🚪️admission/🟦️.ts"));
const {buildDryRunPlanV1, planBuildTasksV1} = await import(join(build, "🧮️task-model/🟦️.ts"));
const projects = Object.fromEntries(fixture.registry.owners.map(({name, root}) => [
  name, {name, root, namedInputs: fixture[name].namedInputs ?? {}, targets: Object.fromEntries(Object.entries(fixture[name].targets).map(
    ([key, target]) => [key, neutralBuildTargetV1(target, `${name}:${key}`)],
  ))},
]));
const [selected] = fixture.expected.selected;
const output = buildDryRunPlanV1(planBuildTasksV1({version: 1, projects, dependencies: []}, {tasks: [selected], authority: "release"}));
deepStrictEqual(output.selected, fixture.expected.selected);
deepStrictEqual(Object.keys(output.tasks.tasks).sort(), fixture.expected.tasks);
const [consumer, dependency] = fixture.expected.edge;
deepStrictEqual(output.tasks.dependencies, {[consumer]: [dependency], [dependency]: []});
equal(projects.app.targets.generate.execution.kind, "noop");
equal(projects.app.targets.unrelated.execution.kind, "command");
ok(fixture.script.startsWith("throw "));
const sqlite = new Database(":memory:");
try {
  const oracle = sqlite.query(`
    with recursive closure(id) as (
      values (?1) union select ?2 from closure where id = ?1
    ) select id from closure order by id
  `);
  deepStrictEqual(oracle.all(consumer, dependency).map(row => row.id), fixture.expected.tasks);
} finally {
  sqlite.close();
}

const [managed, generator] = await Promise.all(live.owners.map(async spec => {
  const owner = owners.owners.find(row => row.name === spec.name);
  return {declared: await Bun.file(owner.manifest).json(), script: await Bun.file(join(owner.root, "📜️script.ts")).text(), owner};
}));
equal(managed.declared.targets.generate.executor, "repo:noop");
ok(managed.script.includes('.register("generate", StylingPythonGenerateScript)'));
equal(generator.declared.targets.generate.executor, "repo:script");
ok(generator.script.includes('.register("generate", GenerateScript)'));
ok(await Bun.file(join(generator.owner.root, "Cargo.toml")).exists());
const leaf = fixture.generatedLeaf;
equal(leaf.targets.generate.cache, false);
equal(applyBuildGeneratedTaskDependenciesV1(leaf, {generate: ["unknown:generate"]}).targets.generate.dependsOn[0], "unknown:generate");
throws(() => applyBuildGeneratedTaskDependenciesV1(leaf, {generate: ["lib:generate"]}), /own output/);
console.log("Semio and SQLite reproduced the managed no-op closure. Source evidence can change the uncached generator plan.");
