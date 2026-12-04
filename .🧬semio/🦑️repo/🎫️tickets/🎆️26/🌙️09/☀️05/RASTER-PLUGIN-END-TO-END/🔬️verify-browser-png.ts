import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { PNG } from "pngjs";

const [input, download, canvasWidth, canvasHeight] = process.argv.slice(2);
assert(input && download, "Pass the imported fixture and the downloaded PNG");
const source = PNG.sync.read(readFileSync(input));
const bytes = readFileSync(download);
const exported = PNG.sync.read(bytes);

const width = canvasWidth === undefined ? source.width : Number(canvasWidth);
const height = canvasHeight === undefined ? source.height : Number(canvasHeight);
assert(Number.isSafeInteger(width) && width >= source.width);
assert(Number.isSafeInteger(height) && height >= source.height);
assert.equal(exported.width, width);
assert.equal(exported.height, height);
const left = Math.floor((width - source.width) / 2);
const top = Math.floor((height - source.height) / 2);
const expected = Buffer.alloc(width * height * 4);
const rowBytes = source.width * 4;
for (let row = 0; row < source.height; row++) {
  const offset = row * rowBytes;
  source.data.copy(expected, ((top + row) * width + left) * 4, offset, offset + rowBytes);
}
assert(exported.data.equals(expected), "Exported RGBA differs from the centered fixture and transparent padding");
console.log(JSON.stringify({
  width: exported.width,
  height: exported.height,
  samples: exported.data.length,
  bytes: bytes.length,
  sha256: createHash("sha256").update(bytes).digest("hex"),
}));
