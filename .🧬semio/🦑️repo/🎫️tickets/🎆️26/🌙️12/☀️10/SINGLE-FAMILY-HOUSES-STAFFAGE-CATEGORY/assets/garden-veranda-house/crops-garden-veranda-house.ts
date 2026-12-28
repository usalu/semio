/** 🔎️ Enlarged crops of drawings already written as SVG by `perfection/draw.ts` (with `SVG=1`), several per process: `bun crops-garden-veranda-house.ts <svg> <zoom>,<fx>,<fy>…`; a PNG per crop lands beside the SVG.
 * @see ../../perfection/draw.ts */
import { readFileSync } from "node:fs";
import sharp from "../../../../../../../../../node_modules/sharp";

const [svgPath, ...crops] = process.argv.slice(2);
const svg = readFileSync(svgPath!);
for (const crop of crops) {
  const [zoom, fx, fy] = crop.split(",").map(Number) as [number, number, number];
  const full = await sharp(svg, { density: 300, limitInputPixels: false }).resize(2200 * zoom, 1500 * zoom, { fit: "contain", background: "#ffffff" }).flatten({ background: "#ffffff" }).png().toBuffer();
  const left = Math.round(Math.min(Math.max(fx * 2200 * zoom - 1100, 0), 2200 * (zoom - 1)));
  const top = Math.round(Math.min(Math.max(fy * 1500 * zoom - 750, 0), 1500 * (zoom - 1)));
  const path = svgPath!.replace(/\.svg$/, `.crop-${zoom}-${fx}-${fy}.png`);
  await sharp(full, { limitInputPixels: false }).extract({ left, top, width: 2200, height: 1500 }).png().toFile(path);
  console.log(path);
}
