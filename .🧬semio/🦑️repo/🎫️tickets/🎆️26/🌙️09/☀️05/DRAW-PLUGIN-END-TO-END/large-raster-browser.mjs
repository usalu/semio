import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import sharp from "sharp";
import { createCanvas, loadImage } from "@napi-rs/canvas";

const readJson = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));

/** 🖼️ Encodes an over-page-limit original with opaque swatches for fitted and clipped views. */
export async function largeRaster(format, diagnosticWidth) {
  const [fixture, schema] = await Promise.all([readJson("large-raster-browser.json"), readJson("large-raster-browser.schema.json")]);
  assert(new Ajv({ strict: true }).compile(schema)(fixture));
  assert(format === "png" || format === "jpeg");
  if (diagnosticWidth !== undefined) assert(fixture.diagnosticWidths.includes(diagnosticWidth));
  const width = diagnosticWidth ?? fixture.formats[format].width;
  const height = diagnosticWidth ?? fixture.formats[format].height;
  const channels = format === "png" ? 4 : 3;
  const source = Buffer.alloc(width * height * channels);
  let seed = fixture.seed;
  for (let index = 0; index < source.length; index++) {
    seed ^= seed << 13;
    seed ^= seed >>> 17;
    seed ^= seed << 5;
    source[index] = seed >>> 24;
  }
  const insetX = (width - fixture.swatch) / 2;
  const insetY = (height - fixture.swatch) / 2;
  const swatches = [[insetX, insetY], fixture.nearOriginSwatch];
  const pixel = Buffer.from([...fixture.color, 255].slice(0, channels));
  for (const [left, top] of swatches) {
    assert(Number.isInteger(left) && left >= 0 && left + fixture.swatch <= width);
    assert(Number.isInteger(top) && top >= 0 && top + fixture.swatch <= height);
    for (let y = top; y < top + fixture.swatch; y++) {
      const row = y * width * channels;
      source.fill(pixel, row + left * channels, row + (left + fixture.swatch) * channels);
    }
  }
  const encoder = sharp(source, { raw: { width, height, channels } });
  const image = format === "png" ? encoder.png() : encoder.jpeg({ quality: 100, chromaSubsampling: "4:4:4" });
  const buffer = await image.toBuffer();
  const mimeType = "image/" + format;
  const uriBytes = ("data:" + mimeType + ";base64,").length + Math.ceil(buffer.length / 3) * 4;
  const minimumPages = diagnosticWidth === undefined ? fixture.pages : 1;
  assert(uriBytes > fixture.pageBytes * minimumPages && buffer.length <= fixture.maximumFileBytes, `Invalid large media extent ${buffer.length} / ${uriBytes}`);
  const decoded = await loadImage(buffer);
  assert.deepEqual([decoded.width, decoded.height], [width, height]);
  const check = createCanvas(1, 1).getContext("2d");
  for (const [left, top] of swatches) {
    const half = Math.floor(fixture.swatch / 2);
    check.drawImage(decoded, left + half, top + half, 1, 1, 0, 0, 1, 1);
    const sample = check.getImageData(0, 0, 1, 1).data;
    assert(fixture.color.every((component, index) => Math.abs(sample[index] - component) <= fixture.tolerance));
    assert.equal(sample[3], 255);
  }
  const raster = { width, height, color: fixture.color, tolerance: fixture.tolerance, minimumPixels: fixture.minimumPixels };
  return { raster, buffer, mimeType, name: "raster-proof." + format, uriBytes };
}
