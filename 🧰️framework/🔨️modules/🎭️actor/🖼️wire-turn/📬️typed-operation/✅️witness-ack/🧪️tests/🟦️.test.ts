import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { decodeWitnessPageAckV1, encodeWitnessPageAckV1, type WitnessPageAckV1 } from "../🟦️.ts";

const framing = schema.$defs.Framing.const;

test("witness acknowledgement matches the closed frame and independent byte oracle", () => {
  const oracle = new Ajv().compile(schema);
  for (const raw of cases.valid) {
    const row = raw as WitnessPageAckV1;
    expect(oracle(raw)).toBe(true);
    const prefix = Buffer.from(framing.magic, "utf8"), body = Buffer.alloc(framing.bodyBytes);
    const at = framing.offsets;
    body.writeUInt8(framing.phases.indexOf(row.phase), at.phase);
    body.writeUInt8(framing.outcomes.indexOf(row.outcome), at.outcome);
    body.writeUInt32LE(row.receiver, at.receiver);
    body.writeBigUInt64LE(BigInt(row.operationId), at.operationId);
    body.writeBigUInt64LE(BigInt(row.tokenGeneration), at.tokenGeneration);
    body.writeUInt32LE(row.sequence, at.sequence);
    body.writeUInt8(row.attempt, at.attempt);
    body.writeBigUInt64LE(BigInt(row.admissionGeneration), at.admissionGeneration);
    body.writeBigUInt64LE(BigInt(row.requestId), at.requestId);
    const expected = Buffer.concat([prefix, body]);
    expect(Buffer.from(encodeWitnessPageAckV1(row))).toEqual(expected);
    expect(decodeWitnessPageAckV1(expected)).toEqual(row);
    expect(decodeWitnessPageAckV1(expected.subarray(0, -1))).toBeNull();
    expect(decodeWitnessPageAckV1(Buffer.concat([expected, Buffer.of(0)]))).toBeNull();
    for (const [offset, value] of [[at.phase, 255], [at.outcome, 255], [at.outcome, row.phase === "request" ? 1 : 0]]) {
      const bad = Buffer.from(expected);
      bad[prefix.length + offset!] = value!;
      expect(decodeWitnessPageAckV1(bad)).toBeNull();
    }
  }
  for (const bad of cases.rejected) {
    expect(oracle(bad)).toBe(false);
    expect(() => encodeWitnessPageAckV1(bad as WitnessPageAckV1)).toThrow();
  }
});
