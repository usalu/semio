import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createDefaultContainer, read, write, VK_FORMAT_R8G8B8A8_UNORM } from "ktx-parse";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
for (const item of fixture.cases) {
  const format = createDefaultContainer();
  format.vkFormat = VK_FORMAT_R8G8B8A8_UNORM;
  format.pixelWidth = item.width;
  format.pixelHeight = item.height;
  format.levelCount = 1;
  const levelData = new Uint8Array(Math.max(1, item.width) * Math.max(1, item.height) * 4);
  format.levels = [{ levelData, uncompressedByteLength: levelData.length }];
  const encoded = write(format);
  if (item.extent < 80) {
    assert.throws(() => read(Uint8Array.from(encoded.subarray(0, item.extent))), undefined, item.name);
  } else {
    const { pixelWidth, pixelHeight } = read(encoded);
    const dimensions = pixelWidth > 0 && pixelHeight > 0 ? [pixelWidth, pixelHeight] : null;
    assert.deepEqual(dimensions, item.expected, item.name);
  }
}
console.log(fixture.cases.length + " KTX2 dimension cases matched ktx-parse");
