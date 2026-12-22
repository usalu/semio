import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("🧫️fixtures/🔣️.json", import.meta.url), "utf8"));

/** 🖼️ Frames a header and its segments with `DataView`, the platform's own little-endian writer. */
function frame(header: string, segments: number[][]): Buffer {
  const json = Buffer.from(header, "utf8");
  const prefix = new DataView(new ArrayBuffer(8));
  Buffer.from(law.frameMagic).forEach((byte, index) => prefix.setUint8(index, byte));
  prefix.setUint32(4, json.length, true);
  return Buffer.concat([Buffer.from(prefix.buffer), json, ...segments.map((segment) => Buffer.from(segment))]);
}

describe("inference frame law", () => {
  test("frames match the authored bytes", () => {
    for (const row of law.frames) expect(frame(row.header, row.segments).toString("hex")).toBe(row.frameHex);
  });
  test("a truncated prefix is not a frame", () => {
    for (const hex of law.refused) {
      const bytes = Buffer.from(hex, "hex");
      const complete = bytes.length >= 8 && bytes.subarray(0, 4).toString() === law.frameMagic && 8 + bytes.readUInt32LE(4) <= bytes.length;
      expect(complete).toBe(false);
    }
  });
});
