import {deepStrictEqual, equal, ok} from "node:assert";
import {createHash} from "node:crypto";
import {lstatSync, readFileSync} from "node:fs";
import {join} from "node:path";

const workspaceRoot = process.cwd();
const build = join(workspaceRoot, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const fixture = await Bun.file(join(build, "🕸️graph/🔍️projection/🧪️tests/live-fresh-closure-boundary.json")).json();
const producer = await import(join(build, "🕸️graph/📥️inference/🟨️.mjs"));
const {readBuildOwnerRegistryV1} = await import(join(build, "🕸️graph/🚪️admission/🟦️.ts"));
const registry = readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(workspaceRoot)));
const paths = ["m", "native"].map(branch => join(workspaceRoot, ".cache/b/g", branch, "generations/current.json"));
const held = () => paths.map(path => {
  const stat = lstatSync(path, {bigint: true});
  return [stat.dev, stat.ino, stat.mtimeNs, createHash("sha256").update(readFileSync(path)).digest("hex")];
});
const heads = held();
const selected = fixture.owners[1].name;
const owner = registry.owners.find(row => row.name === selected);
ok(owner);
await producer.libraryBootstrap;
producer.prepareSourceAnalysesV1();
try {
  const facts = await producer.discoverBuildOwnerAdmissionFactsV1(owner, [fixture.name], registry, {
    workspaceRoot,
    selection: {kind: "tasks", tasks: [{project: selected, target: fixture.name, configuration: fixture.mode}], excludeDependencies: true},
    onOwnerDiscoveryPhase: phase => process.stderr.write(phase + "\n"),
  }, [], "commands");
  equal(facts.project.name, selected);
  const generated = facts.commandEffects?.generated?.[fixture.name] ?? facts.generatedDependencies?.[fixture.name];
  ok(Array.isArray(generated), "exact selected command-generated owner facts");
  deepStrictEqual(generated, []);
  ok(facts.files.includes(owner.root + "/📜️script.ts"));
  console.log(JSON.stringify({owner: selected, selected: fixture.name, commandFiles: facts.files.length, generatedDependencies: generated}));
} finally {
  deepStrictEqual(heads, held());
}
