import { Writer } from "protobufjs/minimal";
import { readFileSync } from "node:fs";

const rows = JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️archive-transition.json", "utf8"));
for (const row of rows.filter((entry: { valid: boolean }) => entry.valid)) {
  const writer = Writer.create().uint32(row.tag).uint32(row.ids.length);
  for (const id of row.ids) writer.string(id);
  if (Buffer.from(writer.finish()).toString("hex") !== row.bytes) throw new Error(row.name);
}
console.log("independent protobufjs encoding matches all valid transition fixtures");
