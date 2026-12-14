/** 🖼️ Rasterises SVG files to PNG beside them (white background, given width) for looking at drawings.
 * Usage: `repo tools exec bun -- png.ts <width> <file.svg>...` */
import sharp from "sharp";
import { readFileSync } from "node:fs";

const [width, ...files] = process.argv.slice(2);
for (const file of files) {
  const svg = readFileSync(file);
  const density = Math.min(2400, Math.max(72, (72 * Number(width)) / ((await sharp(svg).metadata()).width ?? 100)));
  await sharp(svg, { density, limitInputPixels: false }).resize({ width: Number(width) }).flatten({ background: "#ffffff" }).png().toFile(file.replace(/\.svg$/u, ".png"));
}
