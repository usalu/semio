import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { PNG } from "pngjs";
import sharp from "sharp";
const path = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🎥️views/🧫️fixtures/📷️fallback.json";
const law = JSON.parse(await readFile(path, "utf8"));
const source = PNG.sync.read(Buffer.from(law.png, "base64"));
assert.deepEqual([source.width, source.height], [law.width, law.height]);
const factor = Math.ceil(Math.max(source.width, source.height) / law.edge);
const [width, height] = law.resized;
assert.deepEqual([width, height], [Math.ceil(source.width / factor), Math.ceil(source.height / factor)]);
const expected = Buffer.alloc(width * height * 4);
for (let row = 0; row < height; row++) for (let column = 0; column < width; column++) {
  const sums = [0, 0, 0, 0]; let count = 0;
  for (let y = row * factor; y < Math.min(source.height, (row + 1) * factor); y++)
    for (let x = column * factor; x < Math.min(source.width, (column + 1) * factor); x++) {
      for (let channel = 0; channel < 4; channel++) sums[channel] += source.data[(y * source.width + x) * 4 + channel];
      count++;
    }
  for (let channel = 0; channel < 4; channel++) expected[(row * width + column) * 4 + channel] = Math.floor(sums[channel] / count);
}
assert.deepEqual(expected, Buffer.from(law.expectedRgba, "base64"));
const jpeg = await sharp(Buffer.from(law.jpeg, "base64")).metadata();
assert.deepEqual([jpeg.format, jpeg.width, jpeg.height], ["jpeg", law.width, law.height]);
const small = PNG.sync.read(Buffer.from(law.small, "base64"));
assert.deepEqual([small.width, small.height], [2, 2]);
console.log("pngjs box-filter and Sharp JPEG baselines agree.");
