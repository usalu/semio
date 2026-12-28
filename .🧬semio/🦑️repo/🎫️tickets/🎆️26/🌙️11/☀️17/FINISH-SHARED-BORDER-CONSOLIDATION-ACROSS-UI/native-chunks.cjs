const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { crc32 } = require("node:zlib");
const fixture = JSON.parse(readFileSync("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🧪️tests/🧫️fixtures/🌧️native-chunks/🔣️.json", "utf8"));
for (const row of fixture.cases) {
  const expected = new TextEncoder().encode(row.text);
  const bytes = Buffer.concat(row.chunks.map(chunk => Buffer.from(chunk)));
  for (const width of fixture.windows) {
    assert(width > 0 && width <= 64);
    let digest = 0;
    for (let offset = 0; offset < bytes.length; offset += width) digest = crc32(bytes.subarray(offset, offset + width), digest);
    assert.equal(digest, crc32(expected));
    assert.deepEqual([...bytes], [...expected]);
  }
}
console.log(fixture.cases.length * fixture.windows.length, "UTF-8 window checks passed");
