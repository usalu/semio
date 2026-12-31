import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";

const [path, assets, ...extra] = process.argv.slice(2);
assert.ok(path && !extra.length, "Provide the plane fixture and optionally the asset fixture");
const source = await readFile(path, "utf8");
let sampleCount = 0;
for (const row of source.trim().split("\n")) {
  const [kind, layer, rect, hex, partitions] = row.split("|");
  assert.ok(rect && hex && partitions && Number(layer) >= 0);
  const corners = rect.split(",").map(Number);
  const [top, left, bottom, right] = corners;
  assert.ok(corners.length === 4 && corners.every(Number.isInteger));
  const width = right! - left!, height = bottom! - top!;
  const channels = kind === "rgba" ? 4 : 1;
  assert.ok(kind === "rgba" || kind === "mask");
  const expected = Buffer.from(hex, "hex"), chunks = partitions.split(",").map(Number);
  assert.equal(expected.length, width * height * channels);
  assert.equal(chunks.reduce((sum, length) => sum + length, 0), width * height);
  let sampleOffset = 0;
  const pages = chunks.map(length => {
    assert.ok(length > 0 && length <= 1024);
    const start = sampleOffset;
    sampleOffset += length;
    return expected.subarray(start * channels, sampleOffset * channels);
  });
  const image = sharp(Buffer.concat(pages), { raw: { width, height, channels } });
  const emitted = await (channels === 1 ? image.extractChannel(0) : image).raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([emitted.info.width, emitted.info.height, emitted.info.channels], [width, height, channels]);
  assert.deepEqual(emitted.data, expected);
  sampleCount += sampleOffset;
}
console.log(`Sharp matched ${sampleCount} layer RGBA and mask samples from the neutral PSD page vectors`);

const rect = (value: string) => {
  const [top, left, bottom, right] = value.split(",").map(Number);
  assert.ok(top !== undefined && left !== undefined && bottom !== undefined && right !== undefined);
  return { top, left, bottom, right, width: right - left, height: bottom - top };
};
if (assets) {
  const vectors = (await readFile(assets, "utf8")).trim().split("\n");
  for (const row of vectors) {
    const [kind, original, destination, fill, input, expected] = row.split("|");
    assert.ok(original && destination && fill && input && expected);
    const from = rect(original), to = rect(destination), bytes = Buffer.from(input, "hex");
    let image = sharp(bytes, { raw: { width: from.width, height: from.height, channels: kind === "rgba" ? 4 : 1 } });
    if (kind === "mask") {
      const top = Math.min(from.top, to.top), left = Math.min(from.left, to.left);
      const bottom = Math.max(from.bottom, to.bottom), right = Math.max(from.right, to.right);
      const color = Number(fill);
      const padded = await image.extend({
        top: from.top - top, left: from.left - left, bottom: bottom - from.bottom, right: right - from.right,
        background: { r: color, g: color, b: color, alpha: 1 },
      }).png().toBuffer();
      image = sharp(padded).extract({ top: to.top - top, left: to.left - left, width: to.width, height: to.height }).ensureAlpha();
    } else {
      assert.equal(kind, "rgba");
    }
    const asset = await image.raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([asset.info.width, asset.info.height, asset.info.channels], [to.width, to.height, 4]);
    assert.deepEqual(asset.data, Buffer.from(expected, "hex"));
  }
  console.log(`Sharp matched ${vectors.length} retained colour and bounded mask asset cases`);
}
