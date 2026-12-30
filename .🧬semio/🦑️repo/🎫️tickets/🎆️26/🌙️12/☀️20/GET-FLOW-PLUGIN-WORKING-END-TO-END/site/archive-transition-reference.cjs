const fs = require("node:fs");
const { Reader, Writer } = require("protobufjs/minimal");
const { TextDecoder } = require("node:util");
const rows = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
function accepted(bytes) {
  try {
    if (bytes.length > 4096 || (bytes[0] !== 0 && bytes[0] !== 1)) return false;
    const reader = Reader.create(bytes), writer = Writer.create();
    const tag = reader.uint32(), count = reader.uint32();
    if (count > bytes.length - reader.pos) return false;
    writer.uint32(tag).uint32(count);
    for (let i = 0; i < count; i++) { const id = reader.bytes(); new TextDecoder("utf-8", { fatal: true }).decode(id); writer.bytes(id); }
    return reader.pos === bytes.length && Buffer.from(writer.finish()).equals(bytes);
  } catch { return false; }
}
for (const row of rows) { const result = accepted(Buffer.from(row.bytes, "hex")); if (result !== row.valid) throw new Error(`${row.name}: ${result}`); }
console.log(`protobufjs verified ${rows.length} transition payload vectors`);
