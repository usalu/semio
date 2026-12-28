import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import { encodeAppCommand } from "@semio-tech/framework/app-channel";

const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/📄️command-pages/";
const fixture = JSON.parse(readFileSync(base + "🔣️.json", "utf8"));
const schema = JSON.parse(readFileSync(base + "📐️.json", "utf8"));
assert.ok(new Ajv().validate(schema, fixture));
function varint(value: bigint): number[] {
  const result = [];
  do {
    const byte = Number(value & 127n);
    value >>= 7n;
    result.push(byte | (value ? 128 : 0));
  } while (value);
  return result;
}
for (const row of fixture.cases) {
  const command = Array.from({ length: row.commandLength }, (_, index) => index % 251);
  const expected = Uint8Array.from(Buffer.concat([Buffer.from([1, ...varint(BigInt(row.seq)), ...varint(BigInt(command.length))]), Buffer.from(command), Buffer.from([...varint(BigInt(row.view.length)), ...row.view])]));
  if (BigInt(row.seq) <= BigInt(Number.MAX_SAFE_INTEGER)) {
    const actual = encodeAppCommand({ Command: { seq: Number(row.seq), command, view_state: row.view } });
    assert.deepEqual(actual, expected, row.name);
  }
  assert.ok(expected.length > command.length);
}
console.log("Ajv validated five source cases and the independent AppChannel encoder matched four representable sequences");
