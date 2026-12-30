import { expect, test } from "bun:test";
import protobuf from "protobufjs/minimal";
import { resolve } from "node:path";
import vectors from "./replay-channel-envelope.json";

const { encodeReplayEnvelope, decodeReplayEnvelope } = await import(resolve("🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts"));
const bytes = (hex: string) => Uint8Array.from(Buffer.from(hex, "hex"));

test("replay channel envelope matches length-delimited protobuf bytes", () => {
  for (const row of vectors.valid) {
    const body = bytes(row.body);
    const expected = bytes(row.envelope);
    const oracle = protobuf.Writer.create().uint64(row.sequence).bytes(body).finish();
    expect(oracle).toEqual(expected);
    expect(encodeReplayEnvelope(BigInt(row.sequence), body)).toEqual(expected);
    const packet = Uint8Array.of(54, ...expected);
    const position: [number] = [1];
    expect(decodeReplayEnvelope(packet, position)).toEqual({ seq: BigInt(row.sequence), body });
    expect(position[0]).toBe(packet.length);
  }
});

test("replay channel envelope checks exact extent and canonical unsigned values", () => {
  for (const input of vectors.invalid) {
    expect(() => decodeReplayEnvelope(bytes(input), [0])).toThrow();
  }
  const cap = new Uint8Array(vectors.maxBodyLength);
  cap[cap.length - 1] = 71;
  const packet = encodeReplayEnvelope(128n, cap);
  expect(packet).toEqual(protobuf.Writer.create().uint64(128).bytes(cap).finish());
  expect(decodeReplayEnvelope(packet, [0]).body).toEqual(cap);
  expect(() => encodeReplayEnvelope(0n, new Uint8Array(cap.length + 1))).toThrow();
  expect(() => encodeReplayEnvelope(0n, new Uint8Array())).toThrow();
});
