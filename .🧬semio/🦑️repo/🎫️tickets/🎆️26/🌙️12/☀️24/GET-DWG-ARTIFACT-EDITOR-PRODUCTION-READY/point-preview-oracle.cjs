const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const sharp = require(path.join(process.cwd(), "node_modules/sharp"));
const fixture = process.argv[2];
const markers = new Map([
  [1, ""],
  [3, '<path d="M4 4L12 12M4 12L12 4" stroke="white" fill="none"/>'],
]);

async function main() {
  const [, ...rows] = fs.readFileSync(fixture, "utf8").trim().split("\n");
  for (const row of rows) {
    const [mode, paths] = row.split(",").map(Number);
    assert.ok(markers.has(mode));
    const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16">' + markers.get(mode) + "</svg>";
    const { data, info } = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const litPixels = data.filter((value, i) => i % info.channels === info.channels - 1 && value > 0).length;
    assert.equal(Number(litPixels > 0), paths);
    console.log("Point display mode %d produces %d foreground pixels", mode, litPixels);
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
