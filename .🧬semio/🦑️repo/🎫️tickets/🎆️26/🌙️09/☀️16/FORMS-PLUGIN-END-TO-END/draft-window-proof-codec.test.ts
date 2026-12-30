/** 🧪️ Tests exact wire bytes and denial cases before applying the coordinated capture envelope. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readVarintU64, readStr, writeStr, writeVarintU64 } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🟦️.ts";
import { readWindowConfigPackEntry, writeWindowConfigPackEntry } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";
import { readWindowInputGenerations, writeWindowInputGenerations } from "./draft-window-proof-codec.ts";
import fixture from "./draft-window-wire.json" with { type: "json" };

const schema = new Ajv().compile({
  type: "array", maxItems: 4096, items: {
    type: "object", required: ["key", "generation"], additionalProperties: false,
    properties: { key: { type: "string", minLength: 1 }, generation: { type: "string", minLength: 1 } },
  },
});

test("capture bytes roundtrip and remain distinct from the proof-free restore entry", () => {
  const captured: number[] = [];
  writeVarintU64(captured, fixture.reply.in_reply_to);
  writeVarintU64(captured, fixture.reply.entries.length);
  for (const entry of fixture.reply.entries) {
    writeWindowConfigPackEntry(captured, entry);
    writeWindowInputGenerations(captured, entry.input_generations);
  }
  expect(captured).toEqual(fixture.encodedBody);

  const pos: [number] = [0], bytes = Uint8Array.from(fixture.encodedBody);
  expect(readVarintU64(bytes, pos)).toBe(fixture.reply.in_reply_to);
  const count = readVarintU64(bytes, pos);
  const entries = Array.from({ length: count }, () => {
    const entry = readWindowConfigPackEntry(bytes, pos);
    const input_generations = readWindowInputGenerations(bytes, pos);
    expect(schema(input_generations)).toBe(true);
    return { ...entry, input_generations };
  });
  expect(entries).toEqual(fixture.reply.entries);
  expect(pos[0]).toBe(bytes.length);

  const restored: number[] = [];
  writeWindowConfigPackEntry(restored, fixture.reply.entries[0]!);
  expect(restored).toEqual(fixture.encodedBody.slice(2, 11));
});

test.each(fixture.invalid)("$name is refused by both proof codecs", ({ key, generation, duplicate, repeatKey, repeatGeneration }) => {
  const candidate = { key: key.repeat(repeatKey ?? 1), generation: generation.repeat(repeatGeneration ?? 1) };
  const entries = duplicate ? [fixture.reply.entries[0]!.input_generations[0]!, candidate] : [candidate];
  const wire: number[] = [];
  writeVarintU64(wire, entries.length);
  for (const proof of entries) {
    writeStr(wire, proof.key);
    writeStr(wire, proof.generation);
  }
  const header: [number] = [0];
  expect(readVarintU64(Uint8Array.from(wire), header)).toBe(entries.length);
  expect(readStr(Uint8Array.from(wire), header)).toBe(entries[0]!.key);
  expect(() => writeWindowInputGenerations([], entries)).toThrow();
  expect(() => readWindowInputGenerations(Uint8Array.from(wire), [0])).toThrow();
});

test("refuses invalid UTF8, truncated fields and oversized totals", () => {
  for (const invalid of [[1, 1, 255, 1, 71], [1, 2, 195], [129, 32]]) {
    expect(() => readWindowInputGenerations(Uint8Array.from(invalid), [0])).toThrow();
  }
  const entries = Array.from({ length: 130 }, (_, i) => ({ key: String(i).padStart(512, "K"), generation: "G" }));
  const wire: number[] = [];
  writeVarintU64(wire, entries.length);
  for (const proof of entries) {
    writeStr(wire, proof.key);
    writeStr(wire, proof.generation);
  }
  expect(() => writeWindowInputGenerations([], entries)).toThrow();
  expect(() => readWindowInputGenerations(Uint8Array.from(wire), [0])).toThrow();
});
