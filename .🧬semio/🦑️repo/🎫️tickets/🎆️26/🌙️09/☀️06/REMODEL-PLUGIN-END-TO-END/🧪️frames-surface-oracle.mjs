import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const { PNG } = require("pngjs");
const suite = JSON.parse(await readFile(process.argv[2], "utf8"));
const maximumBytes = 1 << 20;
const candidates = [0, 2048, 1024, 512, 256, 128, 64];

for (const item of suite.cases) {
  const { width, height, observations } = item;
  const source = new PNG({ width, height });
  let state = 0x2545f491;
  for (let i = 0; i < source.data.length; i++) {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    source.data[i] = state >>> 24;
  }
  const overlays = Array.from({ length: Math.min(observations, suite.maxPublishedObservations) }, (_, index) => {
    return { kind: "circle", id: `gcp-observation-g${index}-0`, name: `point ${index}`, role: "handle", x: 1 - width / 2 - 6, y: 1 - height / 2 - 6, width: 12, height: 12 };
  });
  const image = candidates.find(edge => {
    const factor = edge === 0 ? 1 : Math.ceil(Math.max(width, height) / edge);
    const sampled = new PNG({ width: Math.ceil(width / factor), height: Math.ceil(height / factor) });
    for (let y = 0; y < sampled.height; y++) {
      for (let x = 0; x < sampled.width; x++) {
        const original = (y * factor * width + x * factor) * 4;
        source.data.copy(sampled.data, (y * sampled.width + x) * 4, original, original + 4);
      }
    }
    const encoded = PNG.sync.write(sampled);
    const record = { kind: "image", id: "picture", name: "picture", dataUrl: "data:image/png;base64," + encoded.toString("base64"), x: -width / 2, y: -height / 2, width, height };
    if (Buffer.byteLength(JSON.stringify([record, ...overlays])) > maximumBytes) return false;
    const decoded = PNG.sync.read(encoded);
    assert.deepEqual([decoded.width, decoded.height], [sampled.width, sampled.height], item.name);
    return true;
  });
  assert.notEqual(image, undefined, item.name);
  assert.equal(image === 0, item.asStored, item.name);
}
console.log(JSON.stringify({ cases: suite.cases.length, maxObservationRecords: suite.maxPublishedObservations }));
