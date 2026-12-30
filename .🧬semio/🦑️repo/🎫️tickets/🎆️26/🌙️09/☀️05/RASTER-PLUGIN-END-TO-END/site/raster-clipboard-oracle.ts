//! 🔬️ Checks the packed clipboard fixture and crop through Sharp without opening a browser.
import assert from "node:assert/strict";
import sharp from "sharp";
const width = 32, height = 32, raw = Buffer.alloc(width * height * 4);
for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) { const at = (y * width + x) * 4; raw[at] = (x * 7 + y * 3) & 255; raw[at + 1] = (x ^ y) & 255; raw[at + 2] = (x * 11 + y * 17) & 255; raw[at + 3] = 255; }
const image = await sharp(raw, { raw: { width, height, channels: 4 } }).png().toBuffer();
const centred = await sharp({ create: { width: 512, height: 512, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite([{ input: image, left: 240, top: 240 }]).raw().toBuffer();
const expected = Buffer.alloc(512 * 512 * 4), crop = Buffer.alloc(7 * 5 * 4);
for (let y = 0; y < 32; y++) raw.copy(expected, ((240 + y) * 512 + 240) * 4, y * 128, (y + 1) * 128);
for (let y = 0; y < 5; y++) raw.copy(crop, y * 28, ((16 + y) * 32 + 16) * 4, ((16 + y) * 32 + 23) * 4);
const selected = await sharp(image).extract({ left: 16, top: 16, width: 7, height: 5 }).ensureAlpha().raw().toBuffer();
assert.deepEqual(centred, expected);assert.deepEqual(selected, crop);
console.log("Sharp independently verified centred fixture and selection crop");
