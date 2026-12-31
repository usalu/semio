import { deflateRawSync } from "node:zlib";
import { expect, test } from "bun:test";
import laws from "./🧫️fixtures/deflate.json" with { type: "json" };
import { validateCompressedEditV1 } from "../🗜️deflate.ts";

const bytes = (hex: string) => Uint8Array.from(Buffer.from(hex, "hex"));
test("native raw-deflate fixtures stream exactly into a bounded transactional validator", async () => {
  for (const law of laws.cases) {
    let count = 0, chunks = 0, finished = false;
    const pattern = new TextEncoder().encode(law.pattern);
    const expected = bytes(law.rawHex);
    const result = await validateCompressedEditV1(law.flags, bytes(law.payloadHex), {
      write(chunk) {
        expect(chunk.byteLength).toBeLessThanOrEqual(65536);
        for (const byte of chunk) expect(byte).toBe(pattern.length ? pattern[count++ % pattern.length] : expected[count++]);
        chunks++;
      },
      finish() { finished = true; return count; },
    }, undefined, law.crc32c);
    expect(result).toBe(law.length);
    expect(count).toBe(law.length);
    expect(finished).toBe(true);
    if (law.length > 65536) expect(chunks).toBeGreaterThan(1);
  }
});

test("wrong codec, extent, malformed stream and cancellation never publish a result", async () => {
  const valid = bytes(laws.cases[1]!.payloadHex);
  let finished = false;
  const sink = { write(_chunk: Uint8Array) {}, finish() { finished = true; return true; } };
  await expect(validateCompressedEditV1(1, valid, sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(9, valid, sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(5, Uint8Array.of(9, ...valid.subarray(1)), sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(5, Uint8Array.of(8, 255, 255), sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(5, Uint8Array.of(129, 128, 128, 64), sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(5, Uint8Array.of(128), sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(5, Uint8Array.of(...Array(11).fill(255)), sink)).rejects.toThrow();
  await expect(validateCompressedEditV1(5, Uint8Array.of(...valid, 0), sink)).rejects.toThrow();
  const controller = new AbortController(); controller.abort();
  await expect(validateCompressedEditV1(5, valid, sink, controller.signal)).rejects.toThrow();
  expect(finished).toBe(false);
});

test("cancellation during inflation stops before commit", async () => {
  const controller = new AbortController(); let writes = 0, finished = false;
  await expect(validateCompressedEditV1(5, bytes(laws.cases[2]!.payloadHex), {
    write() { writes++; controller.abort(); },
    finish() { finished = true; return true; },
  }, controller.signal)).rejects.toThrow();
  expect(writes).toBe(1);
  expect(finished).toBe(false);
});

test("cancellation during asynchronous finalization does not return a result", async () => {
  const controller = new AbortController();
  await expect(validateCompressedEditV1(5, bytes(laws.cases[1]!.payloadHex), {
    write() {},
    async finish() { controller.abort(); return true; },
  }, controller.signal)).rejects.toThrow();
});

test("cancellation interrupts a pending asynchronous validator", async () => {
  const controller = new AbortController();
  await expect(validateCompressedEditV1(5, bytes(laws.cases[2]!.payloadHex), {
    write() { queueMicrotask(() => controller.abort()); return new Promise<void>(() => {}); },
    finish() { throw new Error("must not finish"); },
  }, controller.signal)).rejects.toThrow();
});

test("CRC32C covers kind, flags, extent and compressed bytes before finalization", async () => {
  const law = laws.cases[2]!;
  let finished = false;
  const sink = { write(_chunk: Uint8Array) {}, finish() { finished = true; return true; } };
  await expect(validateCompressedEditV1(law.flags, bytes(law.payloadHex), sink, undefined, (law.crc32c ^ 1) >>> 0)).rejects.toThrow();
  expect(finished).toBe(false);
  await expect(validateCompressedEditV1(law.flags | 2, bytes(law.payloadHex), sink, undefined, law.crc32c)).rejects.toThrow();
  expect(finished).toBe(false);
});

test("CRC32C streams native zlib input across compressed chunk boundaries", async () => {
  let state = 0x12345678;
  const raw = new Uint8Array(150000);
  for (let i = 0; i < raw.length; i++) {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    raw[i] = state & 255;
  }
  const compressed = deflateRawSync(raw);
  expect(compressed.length).toBeGreaterThan(65536);
  const payload = new Uint8Array(3 + compressed.length);
  payload.set([0xf0, 0x93, 0x09]);
  payload.set(compressed, 3);
  let crc = 0xffffffff;
  const frame = new Uint8Array(payload.length + 2);
  frame.set([4, 5]);
  frame.set(payload, 2);
  for (const byte of frame) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (crc & 1 ? 0x82f63b78 : 0);
  }
  let index = 0;
  const result = await validateCompressedEditV1(5, payload, {
    write(chunk) {
      for (const byte of chunk) expect(byte).toBe(raw[index++]);
    },
    finish() { return index; },
  }, undefined, (crc ^ 0xffffffff) >>> 0);
  expect(result).toBe(raw.length);
});
