const fs = require("node:fs"), path = require("node:path"), sharp = require(path.resolve("node_modules/sharp"));
const [out, ...files] = process.argv.slice(2), sizes = [16, 24, 48], cell = 64, parts = [];
(async () => {
  for (const [theme, [fg, bg]] of [["#111111", "#ffffff"], ["#eeeeee", "#18181b"]].entries())
    for (const [row, file] of files.entries())
      for (const [column, size] of sizes.entries()) {
        const svg = fs.readFileSync(file, "utf8").replaceAll("currentColor", fg);
        const left = column * cell, top = (theme * files.length + row) * cell;
        if (column === 0) parts.push({ input: { create: { width: cell * 3, height: cell, channels: 4, background: bg } }, left: 0, top });
        const icon = await sharp(Buffer.from(svg), { density: size * 3 }).resize(size, size).png().toBuffer();
        parts.push({ input: icon, left: left + (cell - size) / 2, top: top + (cell - size) / 2 });
      }
  const sheet = await sharp({ create: { width: cell * 3, height: cell * files.length * 2, channels: 4, background: "#888888" } }).composite(parts).png().toBuffer();
  await sharp(sheet).resize(cell * 3 * 3, cell * files.length * 6, { kernel: "nearest" }).toFile(out);
})();
