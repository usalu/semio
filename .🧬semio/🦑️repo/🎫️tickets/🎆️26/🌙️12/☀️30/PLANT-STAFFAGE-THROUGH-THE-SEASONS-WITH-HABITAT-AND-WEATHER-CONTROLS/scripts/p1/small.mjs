// small.mjs <out-folder> <width> <sheet.png>…: sheets scaled down to <width> pixels for a first look.
import sharp from "sharp";
import { basename, join } from "node:path";
const [out, width, ...sheets] = process.argv.slice(2);
for (const s of sheets) await sharp(s).resize({ width: +width }).png().toFile(join(out, basename(s)));
