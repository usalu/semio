// 🖼️ Renders every flow operator icon at 16, 24 and 48 px, light and dark, one sheet per extension: icon-sheet.cjs <operators.tsv> <output-dir>
const fs = require("node:fs"), path = require("node:path"), sharp = require(path.resolve("node_modules/sharp"));
const [table, out] = process.argv.slice(2);
const fonts = "🧰️framework/🔨️modules";
const outline = path.resolve(fonts, "🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf");
const colour = path.resolve(fonts, "📚️compiler/🌍️world/🔤️fonts/🔤️NotoColorEmoji-subset.ttf");
// 🔤️ Places glyphs as `📚️compiler/😀️emoji` does: one em cell, scaled by the advance, centred between ascender and descender.
const opentype = require(path.resolve("node_modules/opentype.js"));
const load = (file) => { const b = fs.readFileSync(file); return opentype.parse(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)); };
const face = load(outline);
function colourBitmaps() {
  const d = fs.readFileSync(colour);
  const tables = {};
  for (let i = 0; i < d.readUInt16BE(4); i++) tables[d.toString("latin1", 12 + 16 * i, 16 + 16 * i)] = d.readUInt32BE(20 + 16 * i);
  const glyphs = new Map(), cmap = tables.cmap;
  for (let r = 0; r < d.readUInt16BE(cmap + 2); r++) {
    const sub = cmap + d.readUInt32BE(cmap + 8 + 8 * r);
    if (d.readUInt16BE(sub) !== 12) continue;
    for (let g = 0; g < d.readUInt32BE(sub + 12); g++) {
      const at = sub + 16 + 12 * g;
      for (let point = d.readUInt32BE(at); point <= d.readUInt32BE(at + 4); point++) glyphs.set(point, d.readUInt32BE(at + 8) + point - d.readUInt32BE(at));
    }
  }
  const images = new Map(), cblc = tables.CBLC, cbdt = tables.CBDT, list = cblc + d.readUInt32BE(cblc + 8);
  for (let i = 0; i < d.readUInt32BE(cblc + 16); i++) {
    const first = d.readUInt16BE(list + 8 * i), last = d.readUInt16BE(list + 8 * i + 2), header = list + d.readUInt32BE(list + 8 * i + 4);
    if (d.readUInt16BE(header) !== 1 || d.readUInt16BE(header + 2) !== 17) continue;
    for (let glyph = first; glyph <= last; glyph++) {
      const at = cbdt + d.readUInt32BE(header + 4) + d.readUInt32BE(header + 8 + 4 * (glyph - first));
      images.set(glyph, d.subarray(at + 9, at + 9 + d.readUInt32BE(at + 5)));
    }
  }
  return new Map([...glyphs].filter(([, glyph]) => images.has(glyph)).map(([point, glyph]) => [point, images.get(glyph)]));
}
const bitmaps = colourBitmaps();
const cache = new Map();
async function glyph(icon, ink, size) {
  const key = icon + ink + size;
  if (cache.has(key)) return cache.get(key);
  const points = [...icon].map((c) => c.codePointAt(0)).filter((p) => p !== 0xfe0f);
  const png = points.length === 1 ? bitmaps.get(points[0]) : undefined;
  let body;
  if (png) body = `<image width="100" height="100" href="data:image/png;base64,${png.toString("base64")}"/>`;
  else {
    const item = face.charToGlyph(String.fromCodePoint(points[0])), scale = 100 / item.advanceWidth;
    const baseline = 50 + ((face.ascender + face.descender) / 2) * scale;
    body = `<path fill="${ink}" d="${item.getPath(0, baseline, face.unitsPerEm * scale).toPathData(3)}"/>`;
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="${size}" height="${size}">${body}</svg>`;
  cache.set(key, await sharp(Buffer.from(svg)).resize(size, size).png().toBuffer());
  return cache.get(key);
}
(async () => {
  const rows = fs.readFileSync(table, "utf8").trim().split("\n").map((line) => line.split("\t"));
  const names = [...new Set(rows.map((row) => row[0]))];
  const columns = 8, cellWidth = 190, cellHeight = 66;
  for (const name of names) {
    const list = rows.filter((row) => row[0] === name), lines = Math.ceil(list.length / columns), parts = [];
    for (const [theme, [ink, ground]] of [["#111111", "#ffffff"], ["#eeeeee", "#18181b"]].entries()) {
      const offset = theme * lines * cellHeight;
      parts.push({ input: { create: { width: columns * cellWidth, height: lines * cellHeight, channels: 4, background: ground } }, left: 0, top: offset });
      for (const [index, [, operator, icon]] of list.entries()) {
        const left = (index % columns) * cellWidth, top = offset + Math.floor(index / columns) * cellHeight;
        for (const [x, size] of [[4, 16], [26, 24], [56, 48]]) parts.push({ input: await glyph(icon, ink, size), left: left + x, top: top + 2 + Math.floor((48 - size) / 2) });
        const label = `<svg xmlns="http://www.w3.org/2000/svg" width="${cellWidth}" height="14"><text x="2" y="11" font-family="monospace" font-size="10" fill="${ink}">${operator.slice(name.length === 10 ? 11 : name.length + 1)}</text></svg>`;
        parts.push({ input: Buffer.from(label), left, top: top + 50 });
      }
    }
    await sharp({ create: { width: columns * cellWidth, height: lines * cellHeight * 2, channels: 4, background: "#888888" } }).composite(parts).png().toFile(`${out}/operators-${name}.png`);
  }
})();
