/** 📬 Verifies the neutral named Go To envelope with protobufjs's independent length framing. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { join } from "node:path";

const [fixture] = process.argv.slice(2);
assert(fixture, "Provide the named Go To wire fixture.");
const { Reader, Writer } = createRequire(join(process.cwd(), "🌎️hub", "package.json"))("protobufjs/minimal");
const expected = new Uint8Array(Buffer.from((await Bun.file(fixture).text()).trim(), "hex"));
const named = { format: 1, tag: 13, sheet: "Data", relation: "rId1", name: "Sales" };
const encoded = Writer.create().uint32(named.format).uint32(named.tag).string(named.sheet).string(named.relation).string(named.name).finish();
assert.deepEqual([...encoded], [...expected]);
const reader = Reader.create(expected);
assert.deepEqual({
  format: reader.uint32(), tag: reader.uint32(), sheet: reader.string(), relation: reader.string(), name: reader.string(),
}, named);
assert.equal(reader.pos, reader.len);
console.log("protobufjs reproduced and consumed the exact named Go To command fixture.");
