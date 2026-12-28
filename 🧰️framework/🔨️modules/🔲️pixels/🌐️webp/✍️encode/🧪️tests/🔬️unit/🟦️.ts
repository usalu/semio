/** 🧪️ The shared files are reproduced byte for byte and sharp (libwebp) decodes every one to the source pixels; flat drawings stay near libwebp's size. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🔣️.json";
import { WEBP_BUFFERS, encodeWebp, WEBP_MAXIMUM_BAND_BYTES, WebpEncodeJob, type WebpTransform } from "../../🟦️";

function source(rule: string, width: number, height: number): Uint8Array {
  const pixels = new Uint8Array(width * height * 4);
  let state = 0x9e3779b9;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      let colour = [12, 34, 56, 78];
      if (rule === "gradient") colour = [Math.floor((x * 255) / Math.max(1, width - 1)), Math.floor((y * 255) / Math.max(1, height - 1)), 128, Math.floor((x * 255) / Math.max(1, width - 1))];
      else if (rule === "noise") {
        state ^= state << 13;
        state ^= state >>> 17;
        state ^= state << 5;
        state >>>= 0;
        colour = [state & 255, (state >>> 8) & 255, (state >>> 16) & 255, state >>> 24];
      } else if (rule === "many") colour = [(x * 4) % 256, (y * 6) % 256, ((x + y) * 3) % 256, 255];
      else if (rule === "flat") colour = y * 8 >= height * 7 ? [0, 0, 0, 0] : x * 8 >= width && x * 8 < width * 5 && y * 6 >= height && y * 6 < height * 4 ? [220, 40, 40, 255] : x * 8 >= width * 3 && x * 8 < width * 7 && y * 12 >= height * 5 && y * 12 < height * 9 ? [40, 90, 200, 255] : [255, 255, 255, 255];
      else if (rule.startsWith("stripes")) {
        const i = (Math.floor(x / 3) + Math.floor(y / 2)) % Number(rule.slice(7));
        colour = [(i * 53) % 256, (i * 97) % 256, (i * 193) % 256, i ? 255 : 0];
      }
      pixels.set(colour, (y * width + x) * 4);
    }
  }
  return pixels;
}

const decode = (file: Uint8Array) => sharp(file, { failOn: "warning" }).ensureAlpha().raw().toBuffer();
const hex = (file: Uint8Array) => Buffer.from(file).toString("hex");
const fnv1a = (bytes: Uint8Array) => bytes.reduce((hash, byte) => Math.imul(hash ^ byte, 16777619) >>> 0, 2166136261);

/** 🚚️ Pushes eight rows at a time, advances in `quantum` steps and collects the pages. */
function banded(job: WebpEncodeJob, pixels: Uint8Array, width: number, height: number, quantum: number): Uint8Array {
  for (let row = 0; row < height; row += 8) job.pushRows(pixels.subarray(row * width * 4, Math.min(height, row + 8) * width * 4), row);
  let last = 0;
  while (!job.advance(quantum).done) {
    const { completed, total } = job.progress();
    expect(completed).toBeGreaterThanOrEqual(last);
    expect(completed).toBeLessThan(total);
    last = completed;
  }
  expect(job.progress().completed).toBe(job.progress().total);
  const pages: Uint8Array[] = [];
  for (let page = job.takePage(); page; page = job.takePage()) {
    expect(page.length).toBeLessThanOrEqual(WEBP_MAXIMUM_BAND_BYTES);
    pages.push(page);
  }
  return new Uint8Array(Buffer.concat(pages));
}

describe("lossless webp", () => {
  test("shared files, decoded exactly by sharp", async () => {
    for (const row of fixture.cases) {
      const pixels = source(row.rule, row.width, row.height);
      const file = encodeWebp(pixels, row.width, row.height, { transform: row.transform as WebpTransform });
      expect(hex(file)).toBe(row.hex);
      expect(Buffer.from(pixels).equals(await decode(file))).toBe(true);
    }
  });

  test("small quanta over eight-row bands give the same file with rising progress", () => {
    for (const row of fixture.cases) {
      const job = new WebpEncodeJob(row.width, row.height, { transform: row.transform as WebpTransform });
      expect(hex(banded(job, source(row.rule, row.width, row.height), row.width, row.height, 7))).toBe(row.hex);
    }
  });

  test("files across sample pages", async () => {
    for (const row of fixture.pages) {
      const pixels = source(row.rule, row.width, row.height);
      const file = banded(new WebpEncodeJob(row.width, row.height, { transform: row.transform as WebpTransform }), pixels, row.width, row.height, 65536);
      expect([file.length, fnv1a(file)]).toEqual([row.bytes, row.fnv1a]);
      expect(Buffer.from(pixels).equals(await decode(file))).toBe(true);
    }
  });

  test("cancel releases page by page, and refusals", () => {
    const job = new WebpEncodeJob(600, 500);
    job.pushRows(source("flat", 600, 400).subarray(0, 600 * 4 * 400), 0);
    expect(() => job.pushRows(new Uint8Array(600 * 4 * 4), 400)).toThrow("band");
    expect(() => job.pushRows(new Uint8Array(600 * 4 * 8), 0)).toThrow("band");
    job.pushRows(new Uint8Array(600 * 4 * 100), 400);
    job.advance(100);
    job.cancel();
    let turns = 0;
    while (!job.released()) {
      job.advance(Infinity);
      turns++;
    }
    expect(turns).toBeGreaterThan(0);
    expect(job.progress().done).toBe(false);
    expect(job.takePage()).toBeNull();
    for (const row of fixture.refused) expect(() => new WebpEncodeJob(row.width, row.height)).toThrow(row.refusal);
  });

  test("large flat areas and rendered circles stay within one and a half times libwebp", async () => {
    const circles = Array.from({ length: 40 }, (_, i) => `<circle cx="${(i * 197) % 500}" cy="${(i * 331) % 380}" r="${10 + (i % 7) * 5}" fill="hsl(${(i * 47) % 360},70%,50%)" stroke="#000" stroke-width="2"/>`).join("");
    const rendered = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="512" height="384"><rect width="512" height="384" fill="#fff"/>${circles}</svg>`)).ensureAlpha().raw().toBuffer();
    for (const pixels of [source("flat", 512, 384), source("gradient", 512, 384), new Uint8Array(rendered)]) {
      const ours = encodeWebp(pixels, 512, 384);
      const theirs = await sharp(pixels, { raw: { width: 512, height: 384, channels: 4 } }).webp({ lossless: true, exact: true }).toBuffer();
      expect(Buffer.from(pixels).equals(await decode(ours))).toBe(true);
      expect(ours.length).toBeLessThanOrEqual(theirs.length * 1.5);
    }
  });

  test("no buffer above one mebibyte", () => {
    expect<Record<string, number>>({ ...WEBP_BUFFERS }).toEqual(fixture.buffers);
    for (const bytes of Object.values(fixture.buffers)) expect(bytes).toBeLessThanOrEqual(1 << 20);
  });
});
