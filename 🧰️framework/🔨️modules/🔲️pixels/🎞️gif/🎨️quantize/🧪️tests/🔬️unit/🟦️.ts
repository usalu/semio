/** 🧪️ Palettes and indices against the shared cases; sharp (libvips) decodes the written file and measures the error against the flattened source. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🔣️.json";
import { GIF_QUANTIZE_BUFFERS, GifQuantizeJob, quantizeGif } from "../../🟦️";
import { encodeGif } from "../../../🧵️encode-job/🟦️";

function source(rule: string, width: number, height: number): Uint8Array {
  const pixels = new Uint8Array(width * height * 4);
  let state = 0x9e3779b9;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      let colour = [12, 34, 56, 255];
      if (rule === "gradient") colour = [Math.floor((x * 255) / Math.max(1, width - 1)), Math.floor((y * 255) / Math.max(1, height - 1)), 128, Math.floor((x * 255) / Math.max(1, width - 1))];
      else if (rule === "noise") {
        state ^= state << 13;
        state ^= state >>> 17;
        state ^= state << 5;
        state >>>= 0;
        colour = [state & 255, (state >>> 8) & 255, (state >>> 16) & 255, state >>> 24];
      } else if (rule === "many") colour = [(x * 4) % 256, (y * 6) % 256, ((x + y) * 3) % 256, 255];
      else if (rule === "flat") colour = y * 8 >= height * 7 ? [0, 0, 0, 0] : x * 8 >= width && x * 8 < width * 5 && y * 6 >= height && y * 6 < height * 4 ? [220, 40, 40, 255] : x * 8 >= width * 3 && x * 8 < width * 7 && y * 12 >= height * 5 && y * 12 < height * 9 ? [40, 90, 200, 255] : [255, 255, 255, 255];
      pixels.set(colour, (y * width + x) * 4);
    }
  }
  return pixels;
}

const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const fnv1a = (bytes: Uint8Array) => bytes.reduce((hash, byte) => Math.imul(hash ^ byte, 16777619) >>> 0, 2166136261);

/** 🚚️ Pushes eight rows at a time and advances in `quantum` steps. */
function banded(job: GifQuantizeJob, pixels: Uint8Array, width: number, height: number, quantum: number) {
  for (let row = 0; row < height; row += 8) job.pushRows(pixels.subarray(row * width * 4, Math.min(height, row + 8) * width * 4), row);
  while (!job.advance(quantum).done) expect(job.progress().completed).toBeLessThan(job.progress().total);
  return job.result()!;
}

describe("gif quantiser", () => {
  test("shared palettes and indices, checked through sharp", async () => {
    for (const row of fixture.cases) {
      const pixels = source(row.rule, row.width, row.height);
      const image = quantizeGif(pixels, row.width, row.height, { colours: row.colours, dither: row.dither });
      expect([hex(image.palette), hex(image.indices.toArray()), image.transparentIndex, image.exact]).toEqual([row.palette, row.indices, row.transparentIndex, row.exact]);
      const decoded = await sharp(encodeGif(image), { failOn: "warning" }).ensureAlpha().raw().toBuffer();
      const flattened = await sharp(pixels, { raw: { width: row.width, height: row.height, channels: 4 } }).flatten({ background: "#ffffff" }).raw().toBuffer();
      let sum = 0;
      let count = 0;
      for (let i = 0; i < row.width * row.height; i++) {
        const opaque = pixels[i * 4 + 3]! >= 128;
        expect(decoded[i * 4 + 3]).toBe(opaque ? 255 : 0);
        for (let c = 0; opaque && c < 3; c++) {
          sum += Math.abs(flattened[i * 3 + c]! - decoded[i * 4 + c]!);
          count++;
        }
      }
      expect(count ? sum / count : 0).toBeLessThanOrEqual(row.exact ? 1 : row.maximumMeanError);
    }
  });

  test("small quanta over eight-row bands", () => {
    for (const row of fixture.cases) {
      const image = banded(new GifQuantizeJob(row.width, row.height, { colours: row.colours, dither: row.dither }), source(row.rule, row.width, row.height), row.width, row.height, 5);
      expect(hex(image.indices.toArray())).toBe(row.indices);
    }
  });

  test("dither rows and exact runs across sample pages", () => {
    for (const row of fixture.pages) {
      const image = banded(new GifQuantizeJob(row.width, row.height, { colours: row.colours, dither: row.dither }), source(row.rule, row.width, row.height), row.width, row.height, 65536);
      expect([hex(image.palette), fnv1a(image.indices.toArray()), image.transparentIndex, image.exact]).toEqual([row.palette, row.fnv1a, row.transparentIndex, row.exact]);
      const file = encodeGif(image);
      expect([file.length, fnv1a(file)]).toEqual([row.gifBytes, row.gifFnv1a]);
    }
  });

  test("cancel releases page by page, and refusals", () => {
    const job = new GifQuantizeJob(600, 500);
    job.pushRows(source("many", 600, 400), 0);
    expect(() => job.pushRows(new Uint8Array(600 * 4 * 4), 400)).toThrow("band");
    job.pushRows(new Uint8Array(600 * 4 * 100), 400);
    job.advance(10);
    job.cancel();
    while (!job.released()) job.advance(Infinity);
    expect(job.progress().done).toBe(false);
    expect(job.result()).toBeNull();
    for (const row of fixture.refused) expect(() => new GifQuantizeJob(row.width, row.height, { colours: row.colours })).toThrow(row.refusal);
  });

  test("no buffer above one mebibyte", () => {
    expect<Record<string, number>>({ ...GIF_QUANTIZE_BUFFERS }).toEqual(fixture.buffers);
    for (const bytes of Object.values(fixture.buffers)) expect(bytes).toBeLessThanOrEqual(1 << 20);
  });
});
