/** 🗺️ Compares the CSS range with the independently parsed source font cmap. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { parse } = require("opentype.js");

const path = "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf";
const font = parse(Uint8Array.from(readFileSync(path)).buffer);
const codepoints = Object.keys(font.tables.cmap.glyphIndexMap).map(Number);
const expected = new Set([...codepoints, 0xFE0E, 0xFE0F]);
const palette = readFileSync("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎨️palette/🎨️.css", "utf8");

const face = palette.match(/@font-face\s*\{\s*font-family:\s*"Noto Emoji";[^}]+\}/u)?.[0];
assert(face, "Complete regular Noto Emoji declaration");
const range = face.match(/unicode-range:\s*([^;]+);/u)?.[1];
assert(range, "Complete Noto Emoji must declare its browser coverage");
const covered = new Set();
for (const part of range.split(",")) {
  const match = part.trim().match(/^U\+([0-9A-F]+)(?:-([0-9A-F]+))?$/iu);
  assert(match, part);
  const first = Number.parseInt(match[1], 16);
  const last = Number.parseInt(match[2] ?? match[1], 16);
  assert(first <= last && last <= 0x10FFFF, part);
  for (let point = first; point <= last; point += 1) {
    assert(!covered.has(point), "Overlapping range at " + point.toString(16));
    covered.add(point);
  }
}
assert.deepEqual(covered, expected);
assert(!covered.has(0x2212), "Mathematical minus is outside the face");
console.log(JSON.stringify({ mappedCodepoints: codepoints.length, declaredCodepoints: covered.size, ranges: range.split(",").length }));
