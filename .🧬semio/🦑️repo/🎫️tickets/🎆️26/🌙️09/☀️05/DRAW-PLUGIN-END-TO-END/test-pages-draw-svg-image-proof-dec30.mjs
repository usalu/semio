/** 🧪 Independent input/output controls for the pinned Draw SVG image check. */
import assert from "node:assert/strict";
import test from "node:test";
import sharp from "sharp";
import { inspectDrawSvgImage } from "./pages-draw-svg-image-proof-dec30.mjs";

const width = 4;
const height = 2;
const pixels = Buffer.from([
  237, 11, 33, 73, 123, 81, 41, 99, 123, 72, 49, 160,
  45, 193, 21, 69, 34, 2, 41, 95, 98, 250, 237, 101,
]);
const expected = { width, height, pixels };
const png = await sharp(pixels, { raw: { width, height, channels: 3 } }).png().toBuffer();
const uri = bytes => "data:image/png;base64," + bytes.toString("base64");

test("accepts original RGB samples padded to opaque RGBA by the decoder", async () => {
  const result = await inspectDrawSvgImage([uri(png)], expected, png);
  assert.deepEqual(result, { width, height, bytes: png.length });
});

test("rejects a screen-sized image, empty payload, or changed pixels", async () => {
  const reduced = await sharp(png).resize(2, 1).png().toBuffer();
  const changed = Buffer.from(pixels);
  changed[0] = 0;
  const edited = await sharp(changed, { raw: { width, height, channels: 3 } }).png().toBuffer();
  await assert.rejects(inspectDrawSvgImage([uri(reduced)], expected, reduced), /extent differs/);
  await assert.rejects(inspectDrawSvgImage(["data:image/png;base64,"], expected, png), /is empty/);
  await assert.rejects(inspectDrawSvgImage([uri(edited)], expected, edited), /pixel 0 differs/);
});

test("rejects a pixel-identical re-encoding of the saved PNG", async () => {
  const reencoded = await sharp(pixels, { raw: { width, height, channels: 3 } }).png({ compressionLevel: 0 }).toBuffer();
  assert(!reencoded.equals(png));
  await assert.rejects(inspectDrawSvgImage([uri(reencoded)], expected, png), /bytes differ from the saved Draw asset/);
});
