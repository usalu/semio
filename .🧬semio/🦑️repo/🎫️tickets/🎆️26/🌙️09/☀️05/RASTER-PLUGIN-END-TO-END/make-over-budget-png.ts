/** 🖼️ Rewrites the refused import's PNG as one solid image just over the image byte budget, encoded by Sharp. Usage: bun make-over-budget-png.ts <over-budget-png.json> */
import sharp from "sharp";
import { readFileSync, writeFileSync } from "node:fs";

const path = process.argv[2]!;
const text = readFileSync(path, "utf8");
const old = JSON.parse(text) as { base64: string };
const [r, g, b, a] = await sharp(Buffer.from(old.base64, "base64")).raw().toBuffer();
const png = await sharp({ create: { width: 3073, height: 3840, channels: 4, background: { r: r!, g: g!, b: b!, alpha: a! / 255 } } }).png({ compressionLevel: 9 }).toBuffer();
writeFileSync(path, text.replace(/("width":\s*)\d+/, "$13073").replace(/("height":\s*)\d+/, "$13840").replace(old.base64, png.toString("base64")));
console.log([r, g, b, a], png.length);
