/** 🧪️ Banded PNG decoding yields the rows `sharp` decodes, from buffers that do not grow with the picture's height. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { PngDecodeJob } from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const grant = (job: PngDecodeJob) => ({ maximumItems: 64, maximumCopyBytes: job.nextCopyByteDemand() * 64 + 800, maximumCapacityBytes: job.nextCapacityByteDemand(), maximumReleaseBytes: 0, maximumDepth: 1 });
const banded = (data: Uint8Array) => {
  const job = new PngDecodeJob({ data, maxPixels: 16777216, maxBytes: 67108864, maxChunks: 65536 });
  job.banded();
  const rows: number[] = [];
  let capacity = 0, top = 0;
  for (;;) {
    const step = job.advance(grant(job));
    capacity += step.receipt.retainedCapacityBytes;
    const band = job.band();
    if (band) {
      expect([band.top, band.height, band.pixels.length]).toEqual([top++, 1, band.width * 4]);
      expect(job.advance(grant(job)).receipt.copiedItems).toBe(0);
      rows.push(...band.pixels);
      job.resume();
    } else if (step.progress.done) break;
  }
  expect(() => job.result()).toThrow(/band/i);
  return { rows, capacity, height: top };
};
const bytes = (base64: string) => Uint8Array.from(Buffer.from(base64, "base64"));

for (const row of fixture.cases)
  test(`rows of ${row.name} are the whole picture`, async () => {
    const data = bytes(row.base64), oracle = await sharp(Buffer.from(data)).toColourspace("srgb").ensureAlpha().raw().toBuffer();
    const result = banded(data);
    expect(result.height).toBe(row.height);
    if (row.name !== "sixteen-bit") expect(result.rows).toEqual(Array.from(oracle));
    else expect(Math.max(...result.rows.map((value, at) => Math.abs(value - oracle[at]!)))).toBeLessThanOrEqual(1);
  });

test("the buffers of a banded decoding do not grow with the height", async () => {
  const gray = (height: number) => sharp({ create: { width: 64, height, channels: 3, background: "#808080" } }).png({ compressionLevel: 9 }).toBuffer();
  const short = banded(await gray(64)), tall = banded(await gray(1024));
  expect(tall.capacity).toBe(short.capacity);
  expect(tall.height).toBe(1024);
});

test("an interlaced picture is refused at its header", () => {
  expect(() => banded(bytes(fixture.interlaced))).toThrow(/interlaced/);
});

test("cancellation while holding a row prevents reuse", () => {
  const data = bytes(fixture.cases[0]!.base64);
  const job = new PngDecodeJob({ data, maxPixels: 16777216, maxBytes: 67108864, maxChunks: 65536 });
  job.banded();
  while (!job.band()) job.advance(grant(job));
  job.cancel();
  expect(() => job.band()).toThrow();
  expect(() => job.resume()).toThrow();
  expect(() => job.advance(grant(job))).toThrow();
});
