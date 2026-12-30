/** 🖼️ Checks preview pixels and corruption with the platform zlib implementation. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { crc32, inflateSync } from "node:zlib";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const record = encoded => {
  const png = Buffer.from(encoded, "base64");
  assert.equal(png.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
  assert.equal(png.readUInt32BE(16), fixture.width);
  assert.equal(png.readUInt32BE(20), fixture.height);
  assert.equal(png[25], 6);
  const data = [];
  for (let at = 8; at < png.length;) {
    const type = png.toString("ascii", at + 4, at + 8);
    const end = at + 8 + png.readUInt32BE(at);
    assert.equal(crc32(png.subarray(at + 4, end)), png.readUInt32BE(end), `${type} CRC`);
    if (type === "IDAT") data.push(png.subarray(at + 8, end));
    at = end + 4;
  }
  return [...inflateSync(Buffer.concat(data))];
};
assert.deepEqual(record(fixture.valid), [0, ...fixture.rgba]);
assert.throws(() => record(fixture.invalidIdatCrc), /IDAT CRC/);
console.log("Valid fixture decodes to the expected RGBA. The corrupt fixture fails the IDAT check.");
