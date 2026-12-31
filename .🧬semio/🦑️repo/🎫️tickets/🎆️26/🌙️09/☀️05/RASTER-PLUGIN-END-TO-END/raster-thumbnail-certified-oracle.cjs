const fs = require("node:fs");
const path = require("node:path");
const sharp = require("sharp");
const law = JSON.parse(fs.readFileSync(path.resolve(__dirname, "../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🖼️thumbnail-work/🧪️tests/🔣️.json"), "utf8"));
async function main() {
  const bytes = Buffer.alloc(law.width * law.height * 4);
  Buffer.from(law.pixel).copy(bytes);
  const w = Math.ceil(law.width / 16), h = Math.ceil(law.height / 16);
  const cell = await sharp(bytes, {raw: {width: law.width, height: law.height, channels: 4}}).extract({left: 0, top: 0, width: w, height: h}).raw().toBuffer();
  const stats = await sharp(cell, {raw: {width: w, height: h, channels: 4}}).stats();
  const found = Array.from(cell.subarray(0, 4));
  found[3] = Math.min(stats.channels[3].max, 64);
  if (JSON.stringify(found) !== JSON.stringify(law.cell)) throw new Error("third-party sparse cell mismatch");
  process.stdout.write("sharp fixture cell agrees\n");
}
main().catch(error => { console.error(error); process.exitCode = 1; });
