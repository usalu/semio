import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const require = createRequire(resolve(process.cwd(), "package.json"));
const sharp = require("sharp");
const fixture = JSON.parse(await readFile(join(ticket, "large-raster-browser.json"), "utf8"));
const { width, height } = fixture.formats.png;
const input = Buffer.alloc(width * height * 4);
let seed = fixture.seed;
for (let index = 0; index < input.length; index++) {
  seed ^= seed << 13;
  seed ^= seed >>> 17;
  seed ^= seed << 5;
  input[index] = seed >>> 24;
}
const left = (width - fixture.swatch) / 2;
const top = (height - fixture.swatch) / 2;
assert(Number.isInteger(left) && Number.isInteger(top));
for (let y = top; y < top + fixture.swatch; y++) {
  for (let x = left; x < left + fixture.swatch; x++) {
    const offset = (y * width + x) * 4;
    input.set([...fixture.color, 255], offset);
  }
}
const png = await sharp(input, { raw: { width, height, channels: 4 } }).png().toBuffer();
const interlaced = await sharp(input, { raw: { width, height, channels: 4 } }).png({ progressive: true }).toBuffer();
const oracle = await sharp(png).ensureAlpha().raw().toBuffer();
const interlacedOracle = await sharp(interlaced).ensureAlpha().raw().toBuffer();
assert.deepEqual(interlacedOracle, input);
assert.equal(interlaced[28], 1);
assert.deepEqual(oracle, input);
assert.equal(png.length, 3549557);
const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
await Promise.all([
  writeFile(join(generated, "paged-png-proof.png"), png),
  writeFile(join(generated, "paged-png-proof.rgba"), oracle),
  writeFile(join(generated, "paged-png-adam7.png"), interlaced),
]);
