import assert from "node:assert/strict";
import { Buffer } from "node:buffer";
import vectors from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🗃️vectors.json" with { type: "json" };
import {
  decodeReplayCommand, decodeReplayReply, encodeReplayCommand, encodeReplayReply,
} from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts";

function neutral(value: unknown): unknown {
  if (typeof value === "bigint") return value.toString();
  if (value instanceof Uint8Array) return Buffer.from(value).toString("hex");
  if (Array.isArray(value)) return value.map(neutral);
  if (value && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([field, item]) => [field, neutral(item)]));
  }
  return value;
}

for (const vector of vectors) {
  const bytes = Buffer.from(vector.hex, "hex");
  const expected = { kind: vector.name, ...vector.fields };
  if (vector.direction === "command") {
    const value = decodeReplayCommand(bytes);
    assert.deepEqual(neutral(value), expected);
    assert.equal(Buffer.from(encodeReplayCommand(value)).toString("hex"), vector.hex);
  } else {
    assert.equal(vector.direction, "reply");
    const value = decodeReplayReply(bytes);
    assert.deepEqual(neutral(value), expected);
    assert.equal(Buffer.from(encodeReplayReply(value)).toString("hex"), vector.hex);
  }
}
assert.equal(vectors.length, 17);
console.log("The production TypeScript codec decoded and encoded all 17 exact vectors.");
