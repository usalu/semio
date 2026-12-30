import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🧪️tests/🧫️fixtures/📐️pixels.json" with { type: "json" };
import { readRasterPixels } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/📐️pixels/🟦️.ts";
import { ingestPickedMedia } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/📥️picked/🟦️.ts";
import { memoryMediaStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🎞️media/🟦️.ts";

test("PNG and all WebP headers match sharp and refuse truncated prefixes", async () => {
  const kinds = new Set<string>();
  for (const [format, options] of [["png", {}], ["webp", { lossless: false }], ["webp", { lossless: true }], ["webp", { lossless: false, alphaQuality: 80 }]] as const) {
    const input = sharp({ create: { width: fixture.width, height: fixture.height, channels: 4, background: { r: 12, g: 34, b: 56, alpha: options && "alphaQuality" in options ? 0.5 : 1 } } });
    const bytes = await (format === "png" ? input.png() : input.webp(options)).toBuffer();
    if (format === "webp") kinds.add(bytes.subarray(12, 16).toString());
    const expected = await sharp(bytes).metadata();
    expect(readRasterPixels("image/" + format, bytes)).toEqual({ width: expected.width, height: expected.height });
    const needed = format === "png" ? 33 : bytes.subarray(12, 16).toString() === "VP8L" ? 25 : 30;
    for (let length = 0; length < needed; length++) expect(readRasterPixels("image/" + format, bytes.subarray(0, length))).toBeUndefined();
  }
  expect(kinds).toEqual(new Set(fixture.webpChunks));
  expect(readRasterPixels("image/png", new Uint8Array(24))).toBeUndefined();
  const png = await sharp({ create: { width: fixture.width, height: fixture.height, channels: 3, background: "red" } }).png().toBuffer();
  const invalid = Buffer.from(png); invalid.writeUInt32BE(0, 16);
  expect(readRasterPixels("image/png", invalid)).toBeUndefined();
  const webp = await sharp(png).webp().toBuffer(); const badRiff = Buffer.from(webp); badRiff.writeUInt32LE(12, 4);
  expect(readRasterPixels("image/webp", badRiff)).toBeUndefined();
});

test("picked image inspects the same first chunk only once", async () => {
  const bytes = await sharp({ create: { width: fixture.width, height: fixture.height, channels: 3, background: "red" } }).png().toBuffer();
  const file = new File([bytes], "image.png", { type: "image/png" });
  let slices = 0;
  const source = { name: file.name, size: file.size, type: file.type, slice(start: number, end: number) { slices++; return file.slice(start, end); } };
  const result = await ingestPickedMedia([source], memoryMediaStore(), file.size, { signal: new AbortController().signal });
  expect(JSON.parse(result[0].contents).pixels).toEqual({ width: fixture.width, height: fixture.height });
  expect(slices).toBe(1);
});
