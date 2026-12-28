/** 🧪️ The row encoding fixture against independent tools: `sharp` turned each picture upright and averaged it, and
 * `@noble/hashes` addressed its tree. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { EncodeJob, ReadJob, RowEncodeJob, TileError } from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import large from "../../🧪️tests/🧫️fixtures/🌅large.json";

test("files rows above the editor pixel cap", async () => {
  expect(large.width * large.height).toBeGreaterThan(4_194_304);
  const image = sharp({ create: { width: large.width, height: large.height, channels: 4, background: { r: large.red, g: large.green, b: large.blue, alpha: large.alpha / 255 } } });
  const patches = await Promise.all(large.patches.map(async patch => ({ input: await sharp({ create: { width: patch.width, height: patch.height, channels: 4, background: { r: patch.red, g: patch.green, b: patch.blue, alpha: 1 } } }).png().toBuffer(), left: patch.left, top: patch.top })));
  const pixels = await image.composite(patches).raw().toBuffer();
  const blobs = new Map<string, Uint8Array>();
  const job = new RowEncodeJob(large.width, large.height, 1, 32);
  let row = 0;
  while (!job.result) {
    while (job.wantsRow) {
      job.accept(pixels.subarray(row * large.width * 4, (row + 1) * large.width * 4));
      row++;
    }
    job.step(blobs, 64);
  }
  expect(row).toBe(large.height);
  const result = new Uint8Array(pixels.length);
  const reader = new ReadJob(job.result, { x: 0, y: 0, width: large.width, height: large.height });
  while (!reader.progress.done) reader.step(result, blobs, 64);
  expect(Buffer.from(result).equals(pixels)).toBe(true);
}, 120_000);

const stored = (width: number, height: number) => {
  const pixels = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) pixels.set([x & 255, y & 255, ((x >> 8) * 64 + (y >> 8) * 16) & 255, (Math.floor(x / 64) + Math.floor(y / 64)) % 5 === 4 ? (x + y) & 255 : 255], (y * width + x) * 4);
  return pixels;
};
const upright = async (pixels: Uint8Array, width: number, height: number, orientation: number) => {
  if (orientation === 1) return Buffer.from(pixels);
  const tiff = await sharp(Buffer.from(pixels), { raw: { width, height, channels: 4 } }).withMetadata({ orientation }).tiff({ compression: "none" }).toBuffer();
  return sharp(tiff).autoOrient().ensureAlpha().raw().toBuffer();
};
const feed = (job: RowEncodeJob, pixels: Uint8Array, width: number, height: number, blobs: Map<string, Uint8Array>, units: number) => {
  let row = 0;
  while (!job.result) {
    while (row < height && job.wantsRow) job.accept(pixels.subarray(row * width * 4, ++row * width * 4));
    const before = job.progress.completed;
    job.step(blobs, units);
    expect(job.progress.completed - before).toBeLessThanOrEqual(units);
  }
};

for (const row of fixture.cases)
  test(`encodes ${row.name} from rows`, async () => {
    const pixels = stored(row.width, row.height), blobs = new Map<string, Uint8Array>();
    const job = new RowEncodeJob(row.width, row.height, row.orientation, row.previewSide);
    feed(job, pixels, row.width, row.height, blobs, 1);
    expect(job.wantsRow).toBe(false);
    expect(job.result).toEqual(row.upright);
    expect(job.progress.completed).toBe(job.progress.total);
    const preview = job.preview();
    expect([preview.width, preview.height, Array.from(preview.pixels)]).toEqual([row.preview.width, row.preview.height, row.preview.pixels]);
    const turned = await upright(pixels, row.width, row.height, row.orientation);
    const reference = new EncodeJob(row.upright.width, row.upright.height), other = new Map<string, Uint8Array>();
    while (!reference.result) reference.step(turned, other, 64);
    expect(job.result!.root).toBe(reference.result.root);
    expect(blobs.size).toBe(other.size);
    const output = new Uint8Array(turned.length), read = new ReadJob(job.result!, { x: 0, y: 0, width: row.upright.width, height: row.upright.height });
    while (!read.progress.done) read.step(output, blobs, 64);
    expect(Buffer.from(output).equals(turned)).toBe(true);
  });

test("a row is refused while a band waits, and a foreign length always", () => {
  const job = new RowEncodeJob(4, 200, 1, 4);
  expect(() => job.accept(new Uint8Array(15))).toThrow(TileError);
  for (let row = 0; row < 128; row++) job.accept(new Uint8Array(16));
  expect(job.wantsRow).toBe(false);
  expect(() => job.accept(new Uint8Array(16))).toThrow(TileError);
  job.step(new Map(), 1);
  expect(job.wantsRow).toBe(true);
  expect(() => new RowEncodeJob(4, 4, 9, 4)).toThrow(TileError);
});
