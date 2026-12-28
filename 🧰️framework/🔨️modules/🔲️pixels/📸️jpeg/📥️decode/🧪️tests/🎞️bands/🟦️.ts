/** 🧪️ Banded JPEG decoding yields the samples of the whole decoding, checked against `sharp`, from buffers that do not
 * grow with the picture's height. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import { JpegDecodeJob, type JpegGrant } from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const request = (data: Uint8Array) => ({ data, maxPixels: 16777216, maxBytes: 67108864, maxSegments: 65536, maxWorkingBytes: 536870912 });
const grant = (job: JpegDecodeJob): JpegGrant => ({ maximumItems: 1, maximumCopyBytes: job.nextCopyBytes(), maximumCapacityBytes: job.nextCapacityBytes(), maximumReleaseBytes: 0, maximumDepth: 1 });
const bytes = (base64: string) => Uint8Array.from(Buffer.from(base64, "base64"));
const whole = (data: Uint8Array, denominator: number) => {
  const job = new JpegDecodeJob(request(data));
  job.reduce(denominator);
  while (!job.advance(grant(job)).progress.done);
  return job.result();
};
const banded = (data: Uint8Array, denominator: number) => {
  const job = new JpegDecodeJob(request(data));
  job.reduce(denominator);
  job.banded();
  const rows: number[] = [];
  let capacity = 0, top = 0, bands = 0;
  for (;;) {
    const step = job.advance(grant(job));
    capacity += step.receipt.retainedCapacityBytes;
    const band = job.band();
    if (band) {
      expect(band.top).toBe(top);
      expect(band.pixels.length).toBe(band.width * band.height * 4);
      expect(job.advance(grant(job)).receipt.copiedItems).toBe(0);
      rows.push(...band.pixels);
      top += band.height;
      bands++;
      job.resume();
    } else if (step.progress.done) break;
  }
  expect(() => job.result()).toThrow(/band/i);
  return { rows, capacity, bands };
};

for (const row of fixture.cases)
  test(`bands of ${row.name} are the whole picture`, async () => {
    const data = bytes(row.base64), oracle = await sharp(Buffer.from(data)).ensureAlpha().raw().toBuffer();
    for (const denominator of [1, 2, 8]) {
      const image = whole(data, denominator), result = banded(data, denominator);
      expect(result.rows).toEqual(Array.from(image.pixels));
    }
    const full = banded(data, 1).rows;
    expect(full.length).toBe(oracle.length);
    expect(Math.max(...full.map((value, at) => Math.abs(value - oracle[at]!)))).toBeLessThanOrEqual(row.oracleTolerance);
  });

test("the buffers of a banded decoding do not grow with the height", async () => {
  const gray = (height: number) => sharp({ create: { width: 64, height, channels: 3, background: "#808080" } }).jpeg().toBuffer();
  const short = banded(await gray(64), 1), tall = banded(await gray(1024), 1);
  expect(tall.capacity).toBe(short.capacity);
  expect(tall.bands).toBe(short.bands * 16);
});

test("a progressive picture is refused at its frame header", () => {
  expect(() => banded(bytes(fixture.progressive), 1)).toThrow(/sequential/);
});

test("band ownership survives denied grants and cancellation", () => {
  const data = bytes(fixture.cases[0]!.base64), job = new JpegDecodeJob(request(data));
  job.banded();
  while (!job.band()) {
    const before = job.progress();
    expect(job.advance({ ...grant(job), maximumItems: 0 }).receipt.copiedItems).toBe(0);
    expect(job.advance({ ...grant(job), maximumDepth: 0 }).receipt.copiedItems).toBe(0);
    if (job.nextCopyBytes() > 0) expect(job.advance({ ...grant(job), maximumCopyBytes: job.nextCopyBytes() - 1 }).receipt.copiedItems).toBe(0);
    if (job.nextCapacityBytes() > 0) expect(job.advance({ ...grant(job), maximumCapacityBytes: job.nextCapacityBytes() - 1 }).receipt.copiedItems).toBe(0);
    expect(job.progress()).toEqual(before);
    job.advance(grant(job));
  }
  const band = job.band()!, snapshot = band.pixels.slice();
  expect(job.advance(grant(job)).receipt.copiedItems).toBe(0);
  expect(job.band()!.pixels).toEqual(snapshot);
  job.cancel();
  expect(() => job.band()).toThrow();
  expect(() => job.resume()).toThrow();
  expect(() => job.advance(grant(job))).toThrow();
});

test("a missing end marker never completes after the final band", () => {
  const original = bytes(fixture.cases[0]!.base64), job = new JpegDecodeJob(request(original.subarray(0, original.length - 2)));
  job.banded();
  expect(() => {
    for (;;) {
      const progress = job.advance(grant(job)).progress;
      if (job.band()) job.resume();
      else if (progress.done) throw Error("truncated JPEG completed");
    }
  }).toThrow(/Truncated JPEG/);
});
