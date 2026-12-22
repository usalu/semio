import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import sharp from "sharp";
import fixture from "./🧫️fixtures/undo-regions.json";

const { side } = fixture;
const raw = { width: side, height: side, channels: 4 as const };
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
const write = (base: Buffer, input: Buffer, left: number, top: number, width: number, height: number) => sharp(base, { raw }).composite([{ input, raw: { width, height, channels: 4 }, left, top }]).raw().toBuffer();
const read = (base: Buffer, [left, top, width, height]: number[]) => sharp(base, { raw }).extract({ left: left!, top: top!, width: width!, height: height! }).raw().toBuffer();

test("sparse undo rectangles restore the exact bytes Sharp sees", async () => {
  let pixels = Buffer.from(Array.from({ length: side * side }, () => fixture.background).flat());
  expect(key(pixels)).toBe(fixture.initialKey);
  for (const edit of fixture.edits) {
    const after = await write(pixels, Buffer.from(edit.samples, "base64"), edit.x, edit.y, edit.width, edit.height);
    const [left, top, width, height] = edit.changed as [number, number, number, number];
    const undone = await write(after, await read(pixels, edit.changed), left, top, width, height);
    expect(undone.equals(pixels)).toBe(true);
    const bounds = { left: side, top: side, right: 0, bottom: 0 };
    for (let index = 0; index < side * side; index++) {
      if (after.subarray(index * 4, index * 4 + 4).equals(pixels.subarray(index * 4, index * 4 + 4))) continue;
      bounds.left = Math.min(bounds.left, index % side);
      bounds.top = Math.min(bounds.top, Math.floor(index / side));
      bounds.right = Math.max(bounds.right, (index % side) + 1);
      bounds.bottom = Math.max(bounds.bottom, Math.floor(index / side) + 1);
    }
    expect([bounds.left, bounds.top, bounds.right - bounds.left, bounds.bottom - bounds.top]).toEqual(edit.changed);
    pixels = after;
    expect(key(pixels)).toBe(edit.key);
  }
});
