/** 🔮️ Independent oracle of the packed slot words and the layout digest, on node's own Buffer and SHA-256. */
import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/📏️packed-slots.json", import.meta.url), "utf8"));
const pack = (words: readonly number[]): string => {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
};
const digest = (slots: readonly string[], tiles: readonly string[]): string => {
  const hash = createHash("sha256");
  const list = (ids: readonly string[]) =>
    ids.forEach((id) => {
      const length = Buffer.alloc(4);
      length.writeUInt32LE(Buffer.byteLength(id));
      hash.update(length).update(id);
    });
  list(slots);
  hash.update(Buffer.alloc(4, 0xff));
  list(tiles);
  return hash.digest("hex");
};

const stale = JSON.parse(readFileSync(new URL("../🧫️fixtures/👥️stale-slots.json", import.meta.url), "utf8"));

describe("wfc3d set-slot-pins", () => {
  test("skips exactly the slots that no longer take the pin", () => {
    for (const item of stale.cases) {
      const slots = (stale.slots as string[]).filter((id) => !(item.change === "delete-slot" && id === item.target));
      const pinned = slots.filter((id) => !(item.change === "delete-tile") && !(item.change === "restrict" && id === item.target && !item.allowed.includes(stale.tile)));
      expect(pinned).toEqual(item.pinned);
      expect(stale.slots.length - pinned.length).toBe(item.skipped);
    }
  });

  test("packs one little-endian word per slot", () => {
    expect(pack(law.words)).toBe(law.packed);
  });

  test("names the slot and tile layout", () => {
    expect(digest(law.slots, law.tiles)).toBe(law.layout);
    expect(digest([...law.slots].reverse(), law.tiles)).not.toBe(law.layout);
  });

  test("keeps the largest document in one operation", () => {
    const packed = pack(Array.from({ length: law.largeSlots }, (_, index) => index % 2));
    expect(packed.length).toBe(law.largeCharacters);
    expect(createHash("sha256").update(packed).digest("hex")).toBe(law.largeSha256);
    expect(packed.length + law.layout.length).toBeLessThan(law.largestOperationBytes);
  });
});
