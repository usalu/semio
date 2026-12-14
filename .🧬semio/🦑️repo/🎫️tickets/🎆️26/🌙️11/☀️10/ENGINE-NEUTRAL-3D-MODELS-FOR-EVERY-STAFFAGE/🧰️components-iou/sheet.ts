/** 🗂️ Contact sheet of rendered PNG files: one row per given file, labelled by its folder, at a common cell size.
 * Usage: `repo tools exec bun -- sheet.ts <out.png> <columns> <cell px> <file.png>...` */
import sharp from "sharp";
import { basename, dirname } from "node:path";

const [out, columnsText, cellText, ...files] = process.argv.slice(2);
const columns = Number(columnsText), cell = Number(cellText), label = 22;
const tiles = await Promise.all(files.map(async (file, i) => {
  const image = await sharp(file).resize({ width: cell, height: cell, fit: "contain", background: "#ffffff" }).png().toBuffer();
  const text = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${cell}" height="${label}"><rect width="100%" height="100%" fill="#eeeeee"/><text x="4" y="16" font-family="sans-serif" font-size="14">${basename(dirname(file))}</text></svg>`);
  const left = (i % columns) * cell, top = Math.floor(i / columns) * (cell + label);
  return [{ input: text, left, top }, { input: image, left, top: top + label }];
}));
await sharp({ create: { width: columns * cell, height: Math.ceil(files.length / columns) * (cell + label), channels: 3, background: "#ffffff" } }).composite(tiles.flat()).png().toFile(out!);
