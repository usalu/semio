/** 🔮️ Independent oracle of the packed slot words and the two-user undo, on node's own Buffer and SHA-256. */
import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { applyWfc2dMutation, wfc2dInverse, type Wfc2dMutation } from "../../../🟦️.ts";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/📏️packed-slots.json", import.meta.url), "utf8"));
const pack = (words: readonly number[]): string => {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
};
describe("wfc2d set-slot-pins", () => {
  test("packs one little-endian word per slot", () => {
    expect(pack(law.words)).toBe(law.packed);
  });

  test("keeps the largest document in one operation", () => {
    const packed = pack(Array.from({ length: law.largeSlots }, (_, index) => index % 2));
    expect(packed.length).toBe(law.largeCharacters);
    expect(createHash("sha256").update(packed).digest("hex")).toBe(law.largeSha256);
    expect(packed.length + 64).toBeLessThan(law.largestOperationBytes);
  });

  test("undoes and redoes only the slots of the operation", () => {
    const users = law.twoUsers;
    const slots = Array.from({ length: users.slots }, (_, index) => ({ id: `slot-${index}`, x: 0, y: 0, width: 1, height: 1 }));
    const tiles = ["corridor", "room"].map((id) => ({ id, label: id, weight: 1, media: { kind: "color", color: "#000000" } }));
    const base = { schema: "wfc2d", seed: 1, solver: {}, slots, edges: [], tiles, rules: [] } as unknown as Parameters<typeof applyWfc2dMutation>[1];
    const pin = (chosen: readonly number[], tile: string): Wfc2dMutation => ({ SetSlotPins: { slots: chosen.map((at) => `slot-${at}`), tiles: [tile], pins: pack(chosen.map(() => 0)), layout: "" } });
    const pins = (document: typeof base) => slots.map((slot) => document.slots.find((row) => row.id === slot.id)?.pinnedTileId ?? null);
    const operation = pin(users.first, "corridor");
    const undo = wfc2dInverse(operation, base);
    const both = applyWfc2dMutation(pin(users.second, "room"), applyWfc2dMutation(operation, base));
    const deleted = { ...both, slots: both.slots.filter((slot) => slot.id !== `slot-${users.deleted}`) };
    const undone = undo.toReversed().reduce((document, step) => applyWfc2dMutation(step, document), deleted);
    expect(pins(undone)).toEqual(users.afterUndo);
    expect(pins(applyWfc2dMutation(operation, undone))).toEqual(users.afterRedo);
  });
});
