import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";
const path = new URL("../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📋️clipboard/🔣️.json", import.meta.url);
const fixture = JSON.parse(await readFile(path, "utf8"));
for (let i = 0; i < fixture.rgba.length; i++) {
  const pixel = fixture.rgba[i], coverage = fixture.coverage[i] / 255;
  const copied = coverage === 0 ? [0, 0, 0, 0] : [pixel[0], pixel[1], pixel[2], Math.round(pixel[3] * coverage)];
  const alpha = Math.round(pixel[3] * (1 - coverage));
  const cleared = coverage === 1 || (coverage > 0 && alpha === 0) ? [0, 0, 0, alpha] : [pixel[0], pixel[1], pixel[2], alpha];
  assert.deepEqual(copied, fixture.copiedRgba[i]);
  assert.deepEqual(cleared, fixture.cutRgba[i]);
}
const raw = Buffer.from(fixture.copiedRgba.flat());
const png = await sharp(raw, {raw: {width:fixture.width,height:fixture.height,channels:4}}).png().toBuffer();
const decoded = await sharp(png).ensureAlpha().raw().toBuffer();
assert.deepEqual(decoded, raw);
console.log("Raster clipboard coverage fixture and Sharp PNG round-trip passed");
