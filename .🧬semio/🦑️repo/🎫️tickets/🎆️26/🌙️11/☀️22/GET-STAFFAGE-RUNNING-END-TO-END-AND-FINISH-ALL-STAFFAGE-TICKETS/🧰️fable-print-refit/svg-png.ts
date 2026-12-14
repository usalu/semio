/** 🖨️ Rasterises the drawing of one preview SVG (the card region left of its dimension, above its title) to an enlarged PNG on white with sharp (a tool of the ticket, not of the product): `svg-png.ts <in.svg> <out.png> <pixels of the whole card on its longer side>`. The preview SVG is sized in millimetres, for which the pixel size grows with the square of the density. */
import { readFileSync } from "node:fs";
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";

const [source, out, pixels] = process.argv.slice(2);
const svg = readFileSync(source!);
const meta = await sharp(svg).metadata();
const longer = Math.max(meta.width ?? 1, meta.height ?? 1);
const density = Math.max(72, 72 * Math.sqrt(Number(pixels) / longer));
const card = await sharp(svg, { density, limitInputPixels: false }).flatten({ background: "#ffffff" }).png().toBuffer({ resolveWithObject: true });
const { width, height } = card.info;
await sharp(card.data, { limitInputPixels: false }).extract({ left: Math.round(0.07 * width), top: Math.round(0.1 * height), width: Math.round(0.2 * width), height: Math.round(0.26 * height) }).toFile(out!);
