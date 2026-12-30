import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { inflateSync } from "node:zlib";
import sharp from "sharp";

const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
const input = Buffer.from(fixture.valid);
const { data, info } = await sharp(input, { failOn: "warning" }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.deepEqual([info.width, info.height, info.channels], [fixture.width, fixture.height, 4]);
assert.deepEqual([...data], fixture.rgbaRows.flat());

function deflateStream(bytes) {
  const chunks = [];
  for (let offset = 8; offset < bytes.length;) {
    const length = bytes.readUInt32BE(offset);
    if (bytes.toString("ascii", offset + 4, offset + 8) === "IDAT") {
      chunks.push(bytes.subarray(offset + 8, offset + 8 + length));
    }
    offset += length + 12;
  }
  assert.equal(chunks.length, 2);
  return Buffer.concat(chunks);
}

assert.equal(inflateSync(deflateStream(input)).length, fixture.height * (1 + fixture.width * 4));
assert.throws(() => inflateSync(deflateStream(Buffer.from(fixture.adlerMismatch))), { code: "Z_DATA_ERROR" });
console.log("Sharp matched every RGBA pixel. zlib rejected the independent Adler corruption.");
