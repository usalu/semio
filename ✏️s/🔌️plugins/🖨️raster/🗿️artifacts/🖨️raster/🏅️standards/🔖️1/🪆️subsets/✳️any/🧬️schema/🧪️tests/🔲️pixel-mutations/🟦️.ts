import { expect, test } from "bun:test";
import sharp from "sharp";

const width = 6;
const height = 4;
const red = [255, 0, 0, 255];
const blue = [0, 0, 255, 255];
const base = Buffer.alloc(width * height * 4);
base.set(red);
const raw = { width, height, channels: 4 as const };
const changed = (indices: number[], color = blue) => {
  const pixels = Buffer.from(base);
  for (const index of indices) pixels.set(color, index * 4);
  return pixels;
};
const rectangle = (w: number, h: number, color: number[]) => ({ input: Buffer.from(Array.from({ length: w * h }, () => color).flat()), raw: { width: w, height: h, channels: 4 as const } });

test("pixel differential vectors agree with Sharp", async () => {
  const point = await sharp(base, { raw }).composite([{ ...rectangle(1, 1, blue), left: 2, top: 2 }]).raw().toBuffer();
  expect(point).toEqual(changed([14]));
  const filled = await sharp(rectangle(width, height, blue).input, { raw }).composite([{ ...rectangle(1, 1, red), left: 0, top: 0 }]).raw().toBuffer();
  expect(filled).toEqual(changed(Array.from({ length: 23 }, (_, i) => i + 1)));
  const flipped = await sharp(base, { raw }).flop().raw().toBuffer();
  const expectedFlip = Buffer.alloc(base.length);
  expectedFlip.set(red, 5 * 4);
  expect(flipped).toEqual(expectedFlip);
  const rotated = await sharp(base, { raw }).rotate(90).raw().toBuffer({ resolveWithObject: true });
  const expectedRotation = Buffer.alloc(base.length);
  expectedRotation.set(red, 3 * 4);
  expect([rotated.info.width, rotated.info.height]).toEqual([4, 6]);
  expect(rotated.data).toEqual(expectedRotation);
  const selection = await sharp(base, { raw }).composite([{ ...rectangle(3, 1, blue), left: 0, top: 1 }]).raw().toBuffer();
  expect(selection).toEqual(changed([6, 7, 8]));
  const written = await sharp(base, { raw }).composite([{ ...rectangle(1, 1, blue), left: 3, top: 1 }]).raw().toBuffer();
  expect(written).toEqual(changed([9]));
});
