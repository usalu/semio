import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(process.cwd() + "/package.json");
const { Validator } = require("jsonschema");
const base64 = require("base64-js");
const root = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/";
const schema = JSON.parse(readFileSync(root + "🔣️inline-brep-value.schema.json", "utf8"));
const fixture = JSON.parse(readFileSync(root + "🔣️inline-brep-value.fixture.json", "utf8"));
const validator = new Validator();
function admitted(value) {
  if (!validator.validate(value, schema).valid) return false;
  const decoded = Buffer.from(value.packBase64, "base64");
  return decoded.length > 0 && decoded.length <= fixture.candidateMaximumDecodedBytes && decoded.toString("base64") === value.packBase64;
}
assert.ok(admitted(fixture.source));
assert.deepEqual([...base64.toByteArray(fixture.source.packBase64)], fixture.expectedBytes);
assert.equal(base64.fromByteArray(Uint8Array.from(fixture.expectedBytes)), fixture.source.packBase64);
for (const packBase64 of fixture.invalidBase64) assert.equal(admitted({ ...fixture.source, packBase64 }), false);
assert.equal(admitted({ ...fixture.source, packBase64: "AB==" }), false);
assert.ok(admitted({ ...fixture.source, packBase64: Buffer.alloc(fixture.candidateMaximumDecodedBytes).toString("base64") }));
assert.equal(admitted({ ...fixture.source, packBase64: Buffer.alloc(fixture.candidateMaximumDecodedBytes + 1).toString("base64") }), false);
for (const patch of [{ unit: "inch" }, { frame: "left-handed" }, { sourceId: "   " }, { schema: "unknown" }]) assert.equal(admitted({ ...fixture.source, ...patch }), false);
assert.ok(admitted({ ...fixture.source, sourceId: "😀".repeat(256) }));
assert.equal(admitted({ ...fixture.source, sourceId: "😀".repeat(257) }), false);
assert.notEqual(fixture.source.sourceId, fixture.representationId);
console.log("Proposed source schema and opaque byte fixture passed; no BRep pack was decoded.");
