import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import sharp from "sharp";
import fixture from "./🧫️fixtures/two-user-undo.json";

const { side } = fixture;
const raw = { width: side, height: side, channels: 4 as const };
type Write = typeof fixture.a;
const key = (pixels: Buffer) => {
  const length = (value: number, bytes = 8) => {
    const word = Buffer.alloc(8);
    word.writeBigUInt64LE(BigInt(value));
    return word.subarray(0, bytes);
  };
  const hash = createHash("sha256");
  for (const field of [Buffer.from("stdio.semio.image"), length(side, 4), length(side, 4), Buffer.from([1, 8]), length(1), length(0, 4), pixels, length(0, 1), length(0)]) hash.update(length(field.length)).update(field);
  return `image-${hash.digest("hex").slice(0, 16)}`;
};
const named = (write: Write) => {
  const runs = Buffer.from(write.runs, "base64");
  return Array.from({ length: runs.length / 8 }, (_, run) => [runs.readUInt32LE(run * 8), runs.readUInt32LE(run * 8 + 4)] as const).flatMap(([start, length]) => Array.from({ length }, (_, offset) => start + offset));
};
const apply = (base: Buffer, write: Write, samples = Buffer.from(write.samples, "base64")) => {
  const input = Buffer.alloc(write.width * write.height * 4);
  named(write).forEach((pixel, at) => input.set(samples.subarray(at * 4, at * 4 + 4), pixel * 4));
  return sharp(base, { raw }).composite([{ input, raw: { width: write.width, height: write.height, channels: 4 }, left: write.x, top: write.y }]).raw().toBuffer();
};
const at = (pixels: Buffer, index: number) => pixels.subarray(index * 4, index * 4 + 4);
const changed = (before: Buffer, after: Buffer) => Array.from({ length: side * side }, (_, index) => index).filter(index => !at(before, index).equals(at(after, index)));

test("undoing one user's edit keeps the other user's later pixels on every replica", async () => {
  const base = Buffer.from(Array.from({ length: side * side }, () => fixture.background).flat());
  const afterA = await apply(base, fixture.a);
  const afterBoth = await apply(afterA, fixture.b);
  const undone = await apply(base, fixture.b);
  const redone = await apply(await apply(base, fixture.a), fixture.b);
  expect([key(base), key(afterA), key(afterBoth), key(undone)]).toEqual([fixture.keys.base, fixture.keys.afterA, fixture.keys.afterBoth, fixture.keys.undone]);
  expect(redone.equals(afterBoth)).toBe(true);
  const mine = changed(base, afterA);
  const theirs = changed(afterA, afterBoth);
  expect(mine.filter(index => theirs.includes(index)).length).toBeGreaterThan(0);
  expect(theirs.filter(index => !mine.includes(index)).length).toBeGreaterThan(0);
  for (const index of changed(afterBoth, undone)) expect(mine).toContain(index);
  for (const index of theirs) expect(at(undone, index).equals(at(afterBoth, index))).toBe(true);
  const restore = await apply(afterBoth, fixture.a, Buffer.from(mine.flatMap(() => fixture.background)));
  expect(key(restore)).toBe(fixture.keys.inverseApplied);
  for (const index of changed(afterBoth, restore)) expect(mine).toContain(index);
});
