/** 🧬️ Proves whether the grouped fixture is accepted by the current trusted-entry contracts. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { validateTrustedPluginModuleIndexV1, decodeTrustedPluginModuleBundleV1 } from "@semio-tech/plugin-registry/deployment/schema";
import { trustedPluginModuleSourceOfEntryV1 } from "@semio-tech/framework/plugin-module";
const parse = path => JSON.parse(readFileSync(path, "utf8"));
const current = parse("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🔣️.json");
const corpus = parse("🧰️framework/🛍️products/💻️os/🧪️tests/👥️grouped-plugin-module/🔣️.json");
const index = { schema: "semio.os.plugin-module-index/v1", generationId: "b".repeat(64), modules: [corpus.entry] };
const ajv = new Ajv({ strict: false });
ajv.addSchema(parse("🧰️framework/🔨️modules/🛂️manifest/🧬️schema/🔣️.json"));
const indexSchema = ajv.compile({ ...current, $ref: "#/$defs/TrustedPluginModuleIndexV1" });
const manifestSchema = ajv.compile({ ...current, $id: undefined, $ref: "#/$defs/TrustedPluginModuleBundleV1" });
assert.equal(corpus.cases.find(row => row.field === "none").accepted, true);
assert.equal(indexSchema(index), false);
assert.equal(manifestSchema(corpus.manifest), false);
assert.throws(() => validateTrustedPluginModuleIndexV1(index), /record fields differ from the schema/);
assert.throws(() => decodeTrustedPluginModuleBundleV1(new TextEncoder().encode(JSON.stringify(corpus.manifest) + "\n"), trustedPluginModuleSourceOfEntryV1(corpus.entry)), /record fields differ from the schema/);
for (const [family, item, ref] of [["index entry", corpus.entry, "TrustedPluginModuleIndexEntryV1"], ["manifest", corpus.manifest, "TrustedPluginModuleBundleV1"]]) {
  const fields = current.$defs[ref];
  const absent = fields.required.filter(field => !(field in item));
  const extra = Object.keys(item).filter(field => !(field in fields.properties));
  console.log(family, JSON.stringify({ absent, extra }));
}
