/** 🎨️ Independently checks the neutral opaque PSD pixel blend samples. */
import assert from "node:assert/strict";
import sharp from "sharp";
import fixture from "./psd-pixel-blend.json";
for (const mode of ["multiply", "screen"] as const) {
  const actual = await sharp(Buffer.from(fixture.base), { raw: { width: 1, height: 1, channels: 4 } }).composite([{ input: Buffer.from(fixture.front), raw: { width: 1, height: 1, channels: 4 }, blend: mode }]).raw().toBuffer();
  assert.deepEqual([...actual], fixture[mode]);
}
console.log("Sharp agrees with both opaque blend fixtures");
