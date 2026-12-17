import assert from "node:assert/strict";
import { join } from "node:path";
import sharp from "sharp";

const fixture = await Bun.file(join(import.meta.dir, "resize-alpha.fixture.json")).json();
const source = fixture.source;
const target = fixture.target;
const paddedWidth = source.width + 2;
const alpha = Buffer.from(Array.from({ length: paddedWidth * source.height }, (_, index) => {
  const x = Math.max(0, Math.min(source.width - 1, index % paddedWidth - 1));
  return x < source.edgeX ? source.left[3] : source.right[3];
}));
const { data, info } = await sharp(alpha, { raw: { width: paddedWidth, height: source.height, channels: 1 } })
  .affine([2, 0, 0, 1], { odx: 0.5, interpolator: "bilinear", background: "black" })
  .greyscale()
  .raw()
  .toBuffer({ resolveWithObject: true });
assert.deepEqual([info.width, info.height, info.channels], [target.width + 4, target.height, 1]);

const rgba = Buffer.alloc(target.width * target.height * 4);
for (let y = 0; y < target.height; y++) {
  for (let x = 0; x < target.width; x++) {
    const coverage = data[y * info.width + 2 + x];
    if (coverage) rgba.set([source.left[0], source.left[1], source.left[2], coverage], (y * target.width + x) * 4);
  }
}
for (const sample of target.samples) assert.deepEqual([...rgba.subarray(sample.x * 4, (sample.x + 1) * 4)], sample.rgba);
const row = Buffer.concat([
  Buffer.from(Array.from({ length: 31 }, () => source.left).flat()),
  ...target.samples.slice(1, 3).map((sample: { rgba: number[] }) => Buffer.from(sample.rgba)),
  Buffer.alloc(31 * 4),
]);
assert.deepEqual(rgba, Buffer.concat(Array.from({ length: target.height }, () => row)));
console.log("Sharp affine bilinear matched all", rgba.length, "RGBA bytes including the center-aligned alpha edge");
