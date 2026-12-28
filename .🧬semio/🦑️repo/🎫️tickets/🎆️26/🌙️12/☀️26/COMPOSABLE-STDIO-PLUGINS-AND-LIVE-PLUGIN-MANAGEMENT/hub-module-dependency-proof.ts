import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const workspace = new URL("../../../../../../../", import.meta.url);
const framework = new URL("🧰️framework/", workspace);
const registry = new URL("🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/", framework);
const deployment = new URL("📦️deployment/", registry);
const read = async (url: URL) => JSON.parse(await readFile(url, "utf8"));
const contract = await read(new URL("🧬️schema/🔣️.json", deployment));
const manifest = await read(new URL("🔨️modules/🛂️manifest/🧬️schema/🔣️.json", framework));
const fixture = await read(new URL("🧪️tests/🧫️fixtures/🧩️plugin-module/🔣️.json", deployment));
const resolution = await read(new URL("🌎️hub-source/🧪️tests/🧫️fixtures/🔍️resolution/🔣️.json", registry));
const { validateTrustedPluginModuleIndexV1 } = await import(new URL("🧬️schema/🟦️.ts", deployment).href);
const { pluginModuleStoreRecordV1, validatePluginModuleStoreRecordV1 } = await import(new URL("🌎️hub-source/🧬️schema/🟦️.ts", registry).href);
const { hubCatalogClosureV1 } = await import(new URL("🔨️modules/🔌️plugin-module/🌎️hub-source/🔍️resolution/🟦️.ts", framework).href);
const { versionSatisfies } = await import(new URL("🔨️modules/🎠️kernel/🕸️plugin-graph/🟦️.ts", framework).href);
const ajv = new Ajv({ strict: false }).addSchema(manifest).addSchema(contract);
const accepts = ajv.compile({ $ref: contract.$id + "#/$defs/TrustedPluginModuleIndexV1" });

const sample = structuredClone(fixture.index.find(row => row.id === "valid").index);
sample.modules.find(entry => entry.dependencies.length).dependencies = [{ pluginId: "stdio", version: "=0.1.0" }];
assert(accepts(sample), JSON.stringify(accepts.errors));
const admitted = validateTrustedPluginModuleIndexV1(sample);
const pinned = admitted.modules.find(entry => entry.dependencies.length)!;
assert.deepEqual(pinned.dependencies, [{ pluginId: "stdio", version: "=0.1.0" }]);
const cacheRecord = pluginModuleStoreRecordV1(admitted.generationId, pinned, 1);
assert.deepEqual(validatePluginModuleStoreRecordV1(JSON.parse(JSON.stringify(cacheRecord))).entry.dependencies, pinned.dependencies);
for (const row of fixture.index) {
  assert.equal(accepts(row.index), row.schemaValid, row.id);
  if (row.accepted) validateTrustedPluginModuleIndexV1(row.index);
  else assert.throws(() => validateTrustedPluginModuleIndexV1(row.index), undefined, row.id);
}
const index = validateTrustedPluginModuleIndexV1(resolution.index);
for (const row of resolution.closureCases) {
  const candidate = row.versionOverride ? { ...index, modules: index.modules.map(entry => entry.pluginId === row.versionOverride.pluginId ? { ...entry, version: row.versionOverride.version } : entry) } : index;
  assert.deepEqual(hubCatalogClosureV1(candidate, row.pluginId)?.map(entry => entry.pluginId) ?? null, row.closure, row.id);
}
assert.equal(versionSatisfies("9007199254740992.0.0", "=9007199254740993.0.0"), false);
assert.equal(versionSatisfies("18446744073709551615.0.0", "=18446744073709551615.0.0"), true);
assert.equal(versionSatisfies("18446744073709551616.0.0", "=18446744073709551616.0.0"), false);
console.log("Trusted dependency wire, closure, and full unsigned version pins passed");
