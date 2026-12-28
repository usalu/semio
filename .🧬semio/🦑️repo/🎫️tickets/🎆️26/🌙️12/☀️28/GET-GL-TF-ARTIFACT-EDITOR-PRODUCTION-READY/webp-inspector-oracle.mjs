import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";

const { cases } = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const test of cases) {
  const sources = await Promise.all(test.images.map(async image => {
    const bytes = Buffer.alloc(image.length);
    Buffer.from(image.header, "base64").copy(bytes);
    try {
      const { format, width, height } = await sharp(bytes).metadata();
      assert.deepEqual([width, height], [4, 2]);
      return { bytes, mime: "image/" + format };
    } catch (error) {
      if (image.header !== "bm90LXdlYnAtZGF0YQ==") throw error;
      return undefined;
    }
  }));
  const scene = sources[test.extension]?.mime === "image/webp" ? test.extension : sources[test.core] ? test.core : null;
  assert.equal(scene, test.scene, test.name);
  const preferred = sources[scene];
  const preview = preferred?.bytes.length <= 48 * 1024 ? preferred : sources[test.core];
  const uri = preview ? "data:" + preview.mime + ";base64," + preview.bytes.toString("base64") : null;
  assert.equal(uri, test.preview, test.name);
}
console.log("Sharp confirmed the scene and inspector choices in " + cases.length + " WebP preview cases.");
