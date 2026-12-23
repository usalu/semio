/** 🔮️ Independent oracle of the packed tile sets and slot words, on node's own Buffer and SHA-256. */
import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/📏️packed-sets.json", import.meta.url), "utf8"));
const pack = (words: readonly number[]): string => {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
};
const sets = (packed: string): number[][] | null => {
  const bytes = Buffer.from(packed, "base64");
  const listed: number[][] = [];
  for (let at = 0; at < bytes.length; ) {
    const length = bytes.readUInt16LE(at);
    at += 2;
    if (at + length * 2 > bytes.length) return null;
    listed.push(Array.from({ length }, (_, index) => bytes.readUInt16LE(at + index * 2)));
    at += length * 2;
  }
  return listed;
};

describe("wfc3d set-slot-restrictions", () => {
  test("packs every set after its length", () => {
    expect(pack((law.sets as number[][]).flatMap((set) => [set.length, ...set]))).toBe(law.packedSets);
    expect(sets(law.packedSets)).toEqual(law.sets);
    expect(sets(law.truncatedSets)).toBeNull();
  });

  test("keeps the largest document in one operation", () => {
    const words = pack(Array.from({ length: law.largeSlots }, () => 0));
    expect(words.length).toBe(law.largeCharacters);
    expect(createHash("sha256").update(words).digest("hex")).toBe(law.largeSha256);
    expect(words.length + law.layout.length + pack([1, 1]).length).toBeLessThan(law.largestOperationBytes);
  });
});
