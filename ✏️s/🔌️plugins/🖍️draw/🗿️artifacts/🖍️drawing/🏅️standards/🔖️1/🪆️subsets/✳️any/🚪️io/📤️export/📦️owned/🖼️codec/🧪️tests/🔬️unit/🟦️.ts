/** 🧪️ Every codec of the raster export on flat blocks, decoded with sharp. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🔣️.json";
import { RasterCodec, type RasterCodecFormat } from "../../🟦️";

const paint = (row: (typeof fixture.cases)[number]): Uint8Array => {
  const pixels = new Uint8Array(row.width * row.height * 4);
  for (let y = 0; y < row.height; y++)
    for (let x = 0; x < row.width; x++) pixels.set(row.colours[(Math.floor(x / row.block) + Math.floor(y / row.block)) % row.colours.length]!, (y * row.width + x) * 4);
  return pixels;
};
const noise = (width: number, height: number, seed: number): Uint8Array => {
  let state = seed;
  return Uint8Array.from({ length: width * height * 4 }, (_, at) => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    return at % 4 === 3 ? 255 : state & 255;
  });
};
const encode = (format: RasterCodecFormat, row: (typeof fixture.cases)[number], maximum: number): Uint8Array => {
  const job = new RasterCodec(format, { width: row.width, height: row.height, pixels: paint(row) }, { quality: fixture.jpeg.quality, dither: false });
  while (!job.advance(maximum));
  return job.result();
};

describe("raster export codecs", () => {
  test("sharp reads the authored pixels back", async () => {
    for (const row of fixture.cases) {
      const authored = paint(row);
      for (const format of ["webp", "gif", "jpg"] as const) {
        const { data, info } = await sharp(encode(format, row, fixture.maximum)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
        expect([info.width, info.height]).toEqual([row.width, row.height]);
        if (format === "jpg") {
          let worst = 0;
          for (let at = 0; at < data.length; at += 4)
            for (let channel = 0; channel < 3; channel++) worst = Math.max(worst, Math.abs(data[at + channel]! - (authored[at + 3] === 0 ? 255 : authored[at + channel]!)));
          if (!row.transparent) expect(worst).toBeLessThan(fixture.jpeg.tolerance + 1);
        } else
          for (let at = 0; at < data.length; at += 4)
            if (authored[at + 3] === 0) expect(data[at + 3]).toBe(0);
            else expect([...data.subarray(at, at + 4)]).toEqual([...authored.subarray(at, at + 4)]);
      }
    }
  });
  test("a noisy JPEG grows past one page", async () => {
    const { width, height, quality, seed, minimumBytes } = fixture.noise;
    const pixels = noise(width, height, seed);
    const job = new RasterCodec("jpg", { width, height, pixels }, { quality, dither: false });
    while (!job.advance(fixture.maximum));
    expect(minimumBytes).toBeLessThan(job.result().length);
    const info = await sharp(job.result()).metadata();
    expect([info.width, info.height]).toEqual([width, height]);
  });
  test("a file beyond the download limit is refused", () => {
    for (const format of ["webp", "gif", "jpg"] as const) expect(() => encode(format, fixture.cases[0]!, fixture.refusedMaximum)).toThrow("drawing.export.download-size");
  });
  test("an image of several pieces leaves a file of several pages", async () => {
    const { width, height, seed, maximum, minimumBytes } = fixture.paged;
    const pixels = noise(width, height, seed);
    for (const format of ["webp", "gif"] as const) {
      const job = new RasterCodec(format, { width, height, pixels }, { quality: 95, dither: false });
      while (!job.advance(maximum));
      if (format === "webp") expect(job.result().length).toBeGreaterThanOrEqual(minimumBytes);
      const { data, info } = await sharp(job.result()).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      expect([info.width, info.height]).toEqual([width, height]);
      if (format === "webp") expect(Buffer.compare(data, Buffer.from(pixels))).toBe(0);
    }
  });
  test("WebP refuses an oversized stream before it is finalized", async () => {
    const { width, height, seed, maximum, acceptedMaximum } = fixture.webpEarly, pixels = noise(width, height, seed);
    const rejected = new RasterCodec("webp", { width, height, pixels }, { quality: 95, dither: false });
    let failure: unknown;
    try { while (!rejected.advance(maximum)); } catch (error) { failure = error; }
    expect((failure as Error)?.message).toContain("drawing.export.download-size");
    expect((rejected as any).webp.outputLength()).toBe(0);
    expect(() => rejected.result()).toThrow();
    rejected.cancel();
    const accepted = new RasterCodec("webp", { width, height, pixels }, { quality: 95, dither: false });
    while (!accepted.advance(acceptedMaximum));
    const decoded = await sharp(accepted.result()).ensureAlpha().raw().toBuffer();
    expect(Buffer.compare(decoded, Buffer.from(pixels))).toBe(0);
  });


});
