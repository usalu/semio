import {deepStrictEqual, equal, ok} from "node:assert";
import {createHash} from "node:crypto";
import {join} from "node:path";

const root = process.cwd();
const library = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const build = join(library, "🏗️build");
const fixture = await Bun.file(join(build, "🕸️graph/🔍️projection/🧪️tests/live-fresh-closure-boundary.json")).json();
const hash = (bytes: ArrayBuffer) => createHash("sha256").update(new Uint8Array(bytes)).digest("hex");
async function heldJson(path: string, digest: string) {
  const blob = Bun.file(path);
  equal(hash(await blob.arrayBuffer()), digest, path);
  return blob.json();
}
const ownerRegistry = await heldJson(join(root, "📋️build-owners.json"), fixture.registry);
const taxonomy = await heldJson(join(library, "🔣️taxonomy.json"), fixture.taxonomy);
const directory = join(root, ".cache/b/g/m/generations");
const nativePointer = Bun.file(join(root, ".cache/b/g/native/generations/current.json"));
const nativeHead = hash(await nativePointer.arrayBuffer());
const pointer = await heldJson(join(directory, "current.json"), fixture.head);
equal(pointer.generation, fixture.generation);
equal(pointer.manifest, fixture.manifest);
const manifest = await heldJson(join(directory, "m", pointer.manifest + ".json"), fixture.manifest);
const assembly = Bun.file(join(directory, "o", manifest.assembly.sha256 + ".graph"));
const names = fixture.owners.map(row => row.name);
const projects = {};
const declarations = [];
for (const row of fixture.owners) {
  const coordinates = ownerRegistry.owners.find(entry => entry.name === row.name);
  ok(coordinates);
  const project = await heldJson(join(root, coordinates.manifest), row.declared);
  declarations.push(project.targets[fixture.name]);
  equal(hash(await Bun.file(join(root, coordinates.root, "📜️script.ts")).arrayBuffer()), row.script);
  if (row.cargo) {
    equal(hash(await Bun.file(join(root, coordinates.root, "Cargo.toml")).arrayBuffer()), row.cargo);
    equal(taxonomy.generatorContracts[fixture.generator].ownerPath, coordinates.root);
    equal(taxonomy.generatorContracts[fixture.generator].target, `${row.name}:${fixture.name}`);
  }
  const receipt = manifest.assembly.projectFrames[row.name];
  equal(receipt.sha256, row.frame);
  const span = assembly.slice(receipt.offset, receipt.offset + receipt.length);
  equal(hash(await span.arrayBuffer()), row.frame);
  const member = await span.json();
  equal(member.name, row.name);
  equal(member.fragment, manifest.owners[row.name].fragment);
  equal(member.project.root, coordinates.root);
  projects[row.name] = {...member.project, targets: {[fixture.name]: member.project.targets[fixture.name]}};
}

equal(fixture.firstRefusal, "owner-script-present");
equal(declarations[0].executor, "repo:noop");
deepStrictEqual(declarations[0].dependsOn, [`${names[1]}:${fixture.name}`]);
equal(declarations[1].executor, "repo:script");
equal(declarations[1].metadata.semio.execution.kind, "source");
equal(declarations[1].options.command, "repo ./📜️script.ts generate");
const {buildDryRunPlanV1, planBuildTasksV1} = await import(join(build, "🧮️task-model/🟦️.ts"));
const ids = names.map(name => `${name}:${fixture.name}:${fixture.mode}`);
const graph = {version: 1, projects, dependencies: []};
const expected = buildDryRunPlanV1(planBuildTasksV1(graph, {tasks: [ids[0]], authority: fixture.mode}));
deepStrictEqual(expected.selected, [ids[0]]);
deepStrictEqual(Object.keys(expected.tasks.tasks), [ids[1], ids[0]]);
deepStrictEqual(expected.tasks.roots, [ids[1]]);
deepStrictEqual(expected.tasks.dependencies, {[ids[1]]: [], [ids[0]]: [ids[1]]});
const binary = process.argv[2];
if (binary) {
  const env = {...process.env, SEMIO_ADMITTED_GRAPH_WORKER: "1", SEMIO_LANGUAGE: "en"};
  for (const key of ["SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID", "SEMIO_RUNTIME", "SEMIO_REPO_SEAL"]) delete env[key];
  const wire = JSON.stringify({version: 1, operation: "dry-run", graph, request: {
    selection: {operation: "run", task: ids[0], mode: fixture.mode}, args: [], excludeDependencies: false,
    authority: fixture.mode, projectOrder: names, targetOrder: [fixture.name],
  }});
  const result = Bun.spawnSync([binary, "--project-build-graph-v1"], {env, stdin: Buffer.from(wire), timeout: 10000});
  equal(result.exitCode, 0, result.stderr.toString());
  deepStrictEqual(JSON.parse(result.stdout.toString()).plan, expected);
}
equal(hash(await Bun.file(join(directory, "current.json")).arrayBuffer()), fixture.head);
equal(hash(await nativePointer.arrayBuffer()), nativeHead);
console.log("Authenticated both authored owners and retained frames. The Semio plan contains the two configured tasks and one literal prerequisite.");
