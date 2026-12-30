/** 📦️ Checks the neutral archive vector with independent protobuf varints and AJV. */
const assert = require("node:assert/strict"), fs = require("node:fs"), pb = require("protobufjs/minimal"), Ajv = require("ajv/dist/2020");
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/";
const row = JSON.parse(fs.readFileSync(root + "🧪️tests/🔬️unit/archive-stream.json", "utf8"));
const schema = JSON.parse(fs.readFileSync(root + "🗜️codec/📚️archive-and-pack-codecs/🧬️schema/🔣️.json", "utf8"));
const valid = new Ajv({ strict: true }).compile(schema); assert(valid(row), JSON.stringify(valid.errors));
let out = pb.Writer.create().uint32(row.version).bytes(row.parentPack).bytes(row.parentSpr).uint32(row.members.length);
for (const member of row.members) { out.uint32(member.ordinal); for (const label of member.labels) out.string(label); out.bytes(member.envelope); }
assert.equal(Buffer.from(out.finish()).toString("hex"), row.expectedHex);
console.log("schema and independent protobuf encoding passed");
