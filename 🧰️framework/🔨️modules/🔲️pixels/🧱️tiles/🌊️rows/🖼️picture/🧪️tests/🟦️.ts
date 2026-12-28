/** 🧪️ Decoding a picture file into tiles yields the tree of its upright pixels, against `sharp`. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { ReadJob } from "../../../🟦️.ts";
import { PictureTilesJob, pictureLayout } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const bytes = (base64: string) => Uint8Array.from(Buffer.from(base64, "base64"));

for (const row of fixture.cases)
  test(`files the tiles of a ${row.name}`, async () => {
    const data = bytes(row.base64), blobs = new Map<string, Uint8Array>();
    expect(pictureLayout(data)).toEqual({ mediaType: row.mediaType, width: row.width, height: row.height, whole: row.whole } as ReturnType<typeof pictureLayout>);
    const job = new PictureTilesJob(data, fixture.previewSide);
    let done = 0;
    while (!job.result) {
      const progress = job.step(blobs, 1);
      expect(progress.tiles).toBeGreaterThanOrEqual(done);
      done = progress.tiles;
    }
    expect(job.progress.pixels).toBe(job.progress.totalPixels);
    const oracle = await sharp(Buffer.from(data)).autoOrient().ensureAlpha().raw().toBuffer();
    const { width, height } = job.result!, output = new Uint8Array(width * height * 4), read = new ReadJob(job.result!, { x: 0, y: 0, width, height });
    while (!read.progress.done) read.step(output, blobs, 64);
    expect(output.length).toBe(oracle.length);
    expect(Math.max(...output.map((value, at) => Math.abs(value - oracle[at]!)))).toBeLessThanOrEqual(row.mediaType === "image/png" ? 0 : 6);
  });

test("a truncated file never yields a result", () => {
  const data = bytes(fixture.cases[2]!.base64), job = new PictureTilesJob(data.subarray(0, data.length - 20), fixture.previewSide);
  expect(() => { for (let turn = 0; turn < 100_000 && !job.result; turn++) job.step(new Map(), 1); }).toThrow();
  expect(job.result).toBeUndefined();
});

test("anything else is refused before decoding", () => {
  expect(() => new PictureTilesJob(new Uint8Array(64), 32)).toThrow(/Unreadable/);
});
