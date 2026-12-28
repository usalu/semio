import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/";
const law = JSON.parse(readFileSync(root + "📤️export/🧪️tests/🔬️unit/data-uri-shared.json", "utf8"));
const schema = { type: "object", required: ["version", "cases", "media"], additionalProperties: false, properties: { version: { const: 1 }, media: { type: "string", minLength: 1 }, cases: { type: "array", minItems: 1, items: { type: "object", required: ["bytes", "base64"], additionalProperties: false, properties: { bytes: { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } }, base64: { type: "string" } } } } } };
assert.ok(new Ajv().validate(schema, law));
for (const row of law.cases) {
  const encoded = Buffer.from(row.bytes).toString("base64");
  assert.equal(encoded, row.base64);
  assert.equal(Buffer.byteLength(`data:${law.media};base64,${encoded}`), 13 + Buffer.byteLength(law.media) + encoded.length);
}
const owner = readFileSync(root + "🦀️.rs", "utf8");
const imported = readFileSync(root + "📥️import/🦀️.rs", "utf8");
const exported = readFileSync(root + "📤️export/🦀️.rs", "utf8");
for (const name of ["append_base64", "try_encode_data_uri", "data_uri_encoded_len"]) assert.ok(owner.includes("pub fn " + name + "("), name + " must be exported by the IO owner");
assert.ok(!imported.includes("super::encode_data_uri("), "import must use owner IO facade");
assert.ok(!exported.includes("super::data_uri_encoded_len("), "export must use owner IO facade");
console.log("five neutral vectors and shared IO owner boundary verified");

for (const name of ["read_gltf_document", "read_glb_document"]) assert.ok(imported.includes("pub fn " + name + "("), name + " must be exported by schema IO");
const dataUri = readFileSync(root + "📡️data-uri/🦀️.rs", "utf8");
assert.ok(dataUri.includes("pub fn decode_data_uri_at_most("), "bounded data URI decoder must be exported");
assert.ok(dataUri.includes("pub enum DataUriLimitError"), "bounded data URI error must be exported");
