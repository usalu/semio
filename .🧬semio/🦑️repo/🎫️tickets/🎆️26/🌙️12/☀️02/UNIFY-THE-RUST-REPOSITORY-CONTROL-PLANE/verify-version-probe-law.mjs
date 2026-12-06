/** 🧬 Compares native version vectors with the authored ECMAScript regex and Ajv. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const [workspace, ajv] = process.argv.slice(2);
const setup = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup");
const json = path => JSON.parse(readFileSync(join(setup, path), "utf8"));
const table = json("🔣️.json");
const cases = json("📋️report/🧪️tests/native-version.json");
const policy = json("📋️report/🧬️schema/🔣️.json").definitions.NativeVersion.const;
const { default: Ajv } = await import(pathToFileURL(ajv).href);
const valid = new Ajv({ strict: false }).compile({
  type: "object", required: ["probes", "requests", "selected"],
  properties: { probes: {type:"array", items: {
    type:"object", required:["id","output","found"],
    properties:{id:{type:"string"},output:{type:"string"},found:{type:["string","null"]}}
  }}}
});
assert.ok(valid(cases), JSON.stringify(valid.errors));
const selected = table.tools.filter(row => row.probe.mode === "version" && row.probe.pattern.endsWith(policy.versionCapture)
    && row.pin.format === policy.pinFormat && row.locate.length === 1
    && Object.entries(policy.locator).every(([key, value]) => row.locate[0][key] === value)
    && row.locate[0].tool === row.id);
assert.deepEqual(selected.map(row => row.id), cases.selected);
for (const vector of cases.probes) {
  const pattern = selected.find(row => row.id === vector.id).probe.pattern;
  assert.equal(new RegExp(pattern, "mu").exec(vector.output)?.[1] ?? null, vector.found, vector.id);
}
console.log(JSON.stringify({versionPatterns:cases.probes.length, nativeArchiveRows:selected.length}));
