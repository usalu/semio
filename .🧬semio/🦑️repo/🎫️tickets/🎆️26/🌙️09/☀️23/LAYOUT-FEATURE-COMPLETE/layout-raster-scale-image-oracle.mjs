/** 🎞️ Compares the neutral raster scales against Ajv and a real PNG codec. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import sharp from "sharp";

const { directRaster } = JSON.parse(await readFile(process.argv[2], "utf8"));
const valid = new Ajv().compile({ type: "number", exclusiveMinimum: 0, maximum: 16 });
for (const { scale, pixels } of directRaster) {
  const numeric = Number(scale === "inf" ? Infinity : scale === "-inf" ? -Infinity : scale);
  assert.equal(valid(numeric), pixels !== null, String(scale));
  if (pixels === null) continue;
  const [width, height] = [10, 11].map(side => Math.ceil(side * numeric));
  const image = await sharp({ create: { width, height, channels: 3, background: "#ffffff" } }).png().toBuffer();
  const meta = await sharp(image).metadata();
  assert.deepEqual([meta.width, meta.height], pixels, String(scale));
}
console.log(`Ajv admission and Sharp PNG geometry matched all ${directRaster.length} fixture cases.`);
