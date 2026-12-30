import wireLimits from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/📐️policy.json" with { type: "json" };
import coverageLimits from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage/🔣️.json" with { type: "json" };
import assert from "node:assert/strict";
import test from "node:test";
import protobuf from "protobufjs/minimal";
import schema from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📜️replay-coverage-wire/🔣️.json" with { type: "json" };
import { encodeAppCommand, decodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { encodeAppFrame, decodeAppFrame } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts";
import fixture from "./replay-coverage-wire-dec29.json" with { type: "json" };

const fromHex = hex => Uint8Array.from(Buffer.from(hex, "hex"));
const normalize = data => Object.fromEntries(Object.entries(data).map(([field, value]) => [
  field,
  ["operation", "generation", "inspection", "totalBytes", "completed", "total"].includes(field) ? BigInt(value) :
    field === "chunk" ? Uint8Array.from(value) : value,
]));

function referenceBody(fields, value) {
  const writer = protobuf.Writer.create().uint32(schema.actions.indexOf(value.kind));
  for (const field of fields[value.kind]) {
    const data = value[field];
    if (field === "document") writer.string(data);
    else if (field === "chunk") writer.bytes(data);
    else if (field === "indices") {
      writer.uint32(data.length);
      for (const index of data) writer.uint32(index);
    } else if (field === "state") writer.uint32(schema.states.indexOf(data));
    else if (typeof data === "boolean") writer.bool(data);
    else if (typeof data === "string") writer.uint64(data);
    else writer.uint32(data);
  }
  return writer.finish();
}

test("all replay commands and replies match the neutral bytes and the Protobuf varint reference", () => {
  for (const [cases, fields, tag, frame, encode, decode] of [
    [fixture.commands, schema.commandFields, 54, action => ({ ReplayCoverage: { seq: 7n, action } }), encodeAppCommand, decodeAppCommand],
    [fixture.replies, schema.replyFields, 36, reply => ({ ReplayCoverage: { in_reply_to: 7n, reply } }), encodeAppFrame, decodeAppFrame],
  ]) {
    for (const [value, hex] of cases) {
      const expected = fromHex(hex);
      assert.deepEqual(Uint8Array.from(referenceBody(fields, value)), expected, value.kind);
      const envelope = protobuf.Writer.create().uint32(tag).uint64(7).bytes(expected).finish();
      assert.deepEqual(encode(frame(normalize(value))), Uint8Array.from(envelope), value.kind);
      assert.deepEqual(decode(Uint8Array.from(envelope)), frame(normalize(value)), value.kind);
    }
  }
});

test("replay decoder refuses malformed bodies and surplus or noncanonical envelope bytes", () => {
  for (const [cases, tag, decode] of [[fixture.invalidCommands, 54, decodeAppCommand], [fixture.invalidReplies, 36, decodeAppFrame]]) {
    for (const hex of cases) {
      const packet = protobuf.Writer.create().uint32(tag).uint64(7).bytes(fromHex(hex)).finish();
      assert.throws(() => decode(packet), undefined, hex);
    }
  }
  assert.throws(() => decodeAppCommand(Uint8Array.of(54, 135, 0, 3, 3, 1, 1)));
  assert.throws(() => decodeAppCommand(Uint8Array.of(54, 7, 3, 3, 1, 1, 0)));
  assert.throws(() => encodeAppCommand({ ReplayCoverage: { seq: 7n, action: { kind: "append", operation: 1n, generation: 1n, ordinal: 1, offset: 0, frameBytes: 65537, chunk: new Uint8Array(65537) } } }));
});

test("the neutral limits match the mounted codecs at the UTF-8 document boundary", () => {
  assert.deepEqual(schema.limits, {
    bodyBytes: wireLimits.maximumBodyBytes, chunkBytes: coverageLimits.maximumAppendBytes,
    documentBytes: wireLimits.maximumDocumentBytes, items: coverageLimits.maximumPageIndices,
    frames: coverageLimits.maximumFrames, frameBytes: coverageLimits.maximumFrameBytes, totalBytes: coverageLimits.maximumTotalBytes,
  });
  const document = "é".repeat(schema.limits.documentBytes / 2);
  assert.equal(protobuf.util.utf8.length(document), schema.limits.documentBytes);
  const begin = name => ({ ReplayCoverage: { seq: 1n, action: { kind: "begin", document: name, inspection: 2n, frameCount: 1, totalBytes: 1n } } });
  assert.deepEqual(decodeAppCommand(encodeAppCommand(begin(document))), begin(document));
  assert.throws(() => encodeAppCommand(begin(document + "a")), /invalid document/u);
});
