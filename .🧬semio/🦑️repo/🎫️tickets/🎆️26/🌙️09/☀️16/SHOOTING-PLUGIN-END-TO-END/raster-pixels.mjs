/** 🔎️ Prints the SVG and PNG colours of chosen pixels of a real-model shot and the share of flat-area pixels that differ. */
import { join } from "node:path";
import sharp from "sharp";

const out = join(import.meta.dir, "🗑️generated", "real-models");
const name = process.argv[2] ?? "house-shaded";
const read = async (file) => (await sharp(join(out, file)).flatten({ background: "#ffffff" }).removeAlpha().raw().toBuffer({ resolveWithObject: true }));
const svg = await read(`${name}-svg.png`), png = await read(`${name}.png`);
const { width, height } = svg.info;
const at = (image, x, y) => [0, 1, 2].map((channel) => image.data[(y * width + x) * 3 + channel]);
for (const [x, y] of JSON.parse(process.argv[3] ?? "[[737,400],[756,400],[700,292],[650,292]]")) console.log([x, y].join(), "svg", at(svg, x, y).join(), "png", at(png, x, y).join());
const flat = (image, x, y) => [-2, -1, 0, 1, 2].every((dy) => [-2, -1, 0, 1, 2].every((dx) => at(image, x + dx, y + dy).every((value, channel) => Math.abs(value - at(image, x, y)[channel]) <= 3)));
let compared = 0, differing = 0;
for (let y = 2; y < height - 2; y++) for (let x = 2; x < width - 2; x++) {
  if (at(svg, x, y).every((value) => value === 255) || !flat(svg, x, y) || !flat(png, x, y)) continue;
  compared++;
  if (at(svg, x, y).some((value, channel) => Math.abs(value - at(png, x, y)[channel]) > 8)) differing++;
}
console.log(name, "flat pixels", compared, "differing", differing, (differing / compared).toFixed(5));
