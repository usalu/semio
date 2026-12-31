import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const { bytes, headers, rgba } = fixture.embedded;
const reference = Buffer.from(bytes, "base64");
const percent = Array.from(reference, byte => "%" + byte.toString(16).padStart(2, "0")).join("");
for (const { value, encoding } of headers) {
  const request = new URL(value + "," + (encoding === "percent" ? percent : bytes));
  const result = await fetch(request);
  assert.ok(result.ok);
  const input = Buffer.from(await result.arrayBuffer());
  assert.deepEqual(input, reference);
  const image = await sharp(input).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(image.info.width, 1);
  assert.equal(image.info.height, 1);
  assert.deepEqual([...image.data], rgba);
}
console.log("Node data URL decoding and Sharp agreed on all " + headers.length + " inline PNGs.");
