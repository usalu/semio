import { readFileSync } from "node:fs";
import { inflateSync } from "node:zlib";
import { PNG } from "pngjs";

const path = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🖼️thumbnails/🧪️tests/🧫️fixtures/🧨️invalid-pixels.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
for (const test of fixture.cases) {
  const png = Buffer.from(test.pngHex, "hex");
  let at = 8, idat;
  while (at < png.length) {
    const length = png.readUInt32BE(at);
    const type = png.subarray(at + 4, at + 8);
    const data = png.subarray(at + 8, at + 8 + length);
    const actual = Bun.hash.crc32(Buffer.concat([type, data]));
    if (actual !== png.readUInt32BE(at + 8 + length)) throw new Error(test.name + ": CRC mismatch");
    if (type.toString() === "IDAT") idat = data;
    at += 12 + length;
  }
  if (test.reason === "invalid-deflate") {
    let rejected = false;
    try { inflateSync(idat); } catch { rejected = true; }
    if (!rejected) throw new Error("zlib accepted invalid deflate");
    try { PNG.sync.read(png); console.log("pngjs returned pixels for invalid deflate"); } catch { console.log("pngjs rejected invalid deflate"); }
  } else {
    const decoded = inflateSync(idat);
    if (decoded.length !== fixture.expectedFilteredBytes + 1) throw new Error("expected one extra filtered byte");
  }
  console.log(test.name + ": CRCs valid; " + test.reason + " confirmed");
}
