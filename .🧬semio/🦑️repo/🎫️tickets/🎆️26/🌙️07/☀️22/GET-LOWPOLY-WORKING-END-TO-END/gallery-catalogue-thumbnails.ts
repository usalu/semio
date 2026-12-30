/** 🖼️ Encodes Lowpoly's native catalogue pictures for the existing cross-renderer tree thumbnail slot. */
import assert from "node:assert/strict";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PNG } from "pngjs";
import { sampleThumbnailV1, THUMBNAIL_SIDE, thumbnailDataUrlV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/🟦️.ts";

const source = join(import.meta.dir, "🗑️generated", "catalogue-pictures");
const target = join(import.meta.dir, "🗑️generated", "catalogue-thumbnails");
const pictures = readdirSync(source).filter(name => name.endsWith(".png")).sort();
assert.equal(pictures.length, 8);
mkdirSync(target, { recursive: true });

const magnification = 6;
const tile = THUMBNAIL_SIDE * magnification;
const proof = new PNG({ width: tile * 4, height: tile * 2 });
const ids = pictures.map(name => name.slice(0, -4));
for (const [index, name] of pictures.entries()) {
  const { width, height, data } = PNG.sync.read(readFileSync(join(source, name)));
  let left = width, top = height, right = 0, bottom = 0;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const offset = (y * width + x) * 4;
      if (data[offset] === 255 && data[offset + 1] === 255 && data[offset + 2] === 255) {
        data[offset + 3] = 0;
      } else {
        left = Math.min(left, x); top = Math.min(top, y);
        right = Math.max(right, x); bottom = Math.max(bottom, y);
      }
    }
  }
  assert(left < right && top < bottom, name + " has no model pixels");
  const cropWidth = right - left + 1;
  const cropHeight = bottom - top + 1;
  const crop = Buffer.alloc(cropWidth * cropHeight * 4);
  for (let row = 0; row < cropHeight; row++) {
    const offset = ((top + row) * width + left) * 4;
    data.copy(crop, row * cropWidth * 4, offset, offset + cropWidth * 4);
  }
  const cells = sampleThumbnailV1(crop, cropWidth, cropHeight);
  assert(cells);
  const url = thumbnailDataUrlV1(cells);
  assert(url.length <= 512);
  const parts = url.split(",");
  assert.equal(parts[0], "data:image/png;base64");
  const thumbnail = PNG.sync.read(Buffer.from(parts[1]!, "base64"));
  assert.equal(thumbnail.width, THUMBNAIL_SIDE);
  assert.equal(thumbnail.height, THUMBNAIL_SIDE);
  for (let y = 0; y < tile; y++) {
    for (let x = 0; x < tile; x++) {
      const from = (Math.floor(y / magnification) * THUMBNAIL_SIDE + Math.floor(x / magnification)) * 4;
      const to = (((index >> 2) * tile + y) * proof.width + (index % 4) * tile + x) * 4;
      const alpha = thumbnail.data[from + 3]! / 255;
      const background = index < 4 ? 235 : 128;
      for (let channel = 0; channel < 3; channel++) proof.data[to + channel] = Math.round(thumbnail.data[from + channel]! * alpha + background * (1 - alpha));
      proof.data[to + 3] = 255;
    }
  }
  writeFileSync(join(target, ids[index]! + ".txt"), url + "\n");
  console.log(ids[index], url.length, cropWidth, cropHeight);
}
writeFileSync(join(target, "proof.png"), PNG.sync.write(proof));
