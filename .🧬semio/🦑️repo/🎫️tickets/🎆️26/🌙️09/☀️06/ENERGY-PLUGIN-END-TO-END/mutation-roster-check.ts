/** 🧭️ Checks the model aggregate, structural roster, oracle contract and authored vectors. */
import {strict as assert} from "node:assert";
import {readFileSync, existsSync} from "node:fs";
import {join, resolve} from "node:path";

const root = resolve(process.argv[2]!);
const feature = join(root, "🧪️tests/🏛️mutate-energy-model-1");
const mutations = join(root, "🧬️schema/🧬️mutations");
const read = (file: string) => readFileSync(file, "utf8");
const strings = (source: string) => [...source.matchAll(/^    "([a-z0-9-]+)",$/gm)].map(match => match[1]!);
const aggregate = read(join(mutations, "🦀️.rs")).split("pub enum EnergyModelMutation {")[1]!.split("\n}")[0]!;
const variants = [...aggregate.matchAll(/^    ([A-Z][A-Za-z0-9]+)\(/gm)].map(match => match[1]!);
const fixtures = join(mutations, "🧪️tests/🔬️fixtures");
const roster = strings(read(join(fixtures, "🏷️kinds/🦀️.rs")));
const directories = [...read(join(fixtures, "🗂️directories/🦀️.rs")).matchAll(/^    \("([^"]+)", "([^"]+)"\),$/gm)]
  .map(match => [match[1]!, match[2]!] as const);
const references = JSON.parse(read(join(mutations, "🔣️.json"))).oneOf.map((entry: {$ref: string}) => entry.$ref);
const payloadIds: string[] = [];
const descriptors = directories.map(([kind, directory]) => {
  const owner = join(mutations, directory);
  const descriptor = JSON.parse(read(join(owner, "🔣️.json")));
  assert.equal(descriptor.semanticKind, kind, directory);
  const payloadId = JSON.parse(read(join(owner, descriptor.payloadSchema))).$id;
  assert(references.includes(payloadId), `aggregate schema is missing the ${kind} payload`);
  payloadIds.push(payloadId);
  for (const leaf of ["🔺️diff/🦀️.rs", "↩️inverse/🦀️.rs"]) assert(existsSync(join(owner, leaf)), `${kind} requires ${leaf}`);
  const source = read(join(owner, "🦀️.rs"));
  const derived = source.includes("EnergyNativeMutation") && source.includes("#[energy_native(");
  assert(source.includes("protocol::MutationKind") || derived, `${kind} requires a direct or derived MutationKind owner`);
  return descriptor.aggregateVariant as string;
});
assert.deepEqual(descriptors, variants);
assert.deepEqual([...references].sort(), payloadIds.sort());
assert.deepEqual(directories.map(([kind]) => kind), roster);

const {mutationCatalogs, mutationManifests} = JSON.parse(read(join(root, "🔮️oracles/🔣️.json")));
const catalog = mutationCatalogs.find((entry: {id: string}) => entry.id === "energy-model-1-any");
const manifest = mutationManifests.find((entry: {artifact: string}) => entry.artifact === "s.energy.model");
assert.deepEqual(catalog.kinds, roster);
const featureKinds = strings(read(join(feature, "🏷️kinds/🦀️.rs")));
assert.equal(new Set(featureKinds).size, featureKinds.length);
for (const kind of roster) assert(featureKinds.includes(kind), `feature catalogue is missing ${kind}`);
assert.equal(featureKinds.length, roster.length);
const scenarioText = read(join(feature, "🥒️.feature"));
for (const kind of ["configure-air-system", "set-portable-weather", "replace-surface-with-apertures"]) {
  const vector = catalog.vectors.find((entry: {mutationId: string}) => entry.mutationId === kind);
  const registration = manifest.mutations.find((entry: {id: string}) => entry.id === kind);
  const directory = directories.find(([entry]) => entry === kind)![1];
  assert.equal(registration.productionDispatch.variant, descriptors[roster.indexOf(kind)]);
  assert(existsSync(join(mutations, directory, registration.payloadSchema)));
  assert.equal(vector.scenarios.length, 2);
  for (const scenario of vector.scenarios) {
    const row = `| ${scenario.id} | ${directory} | ${scenario.directoryName} |`;
    assert.equal(scenarioText.split(row).length - 1, 2, scenario.id);
    const folder = join(root, "🧪️tests/🧫️fixtures/🧬️mutations", directory, scenario.directoryName);
    for (const leaf of ["📸️snapshot/⬅️before", "🦠️mutation", "📸️snapshot/➡️after", "🔺️diff", "🎯️outcome"]) {
      JSON.parse(read(join(folder, leaf, "🔣️.json")));
    }
  }
}
console.log(`${roster.length} ordered kinds and six new fixture cases registered`);
