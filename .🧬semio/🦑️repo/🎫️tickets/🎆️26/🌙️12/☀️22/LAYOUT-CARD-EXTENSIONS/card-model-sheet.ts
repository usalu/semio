/** Composes every model card SVG of SEMIO_CARD_SVG into one sheet for review. */
import { readdirSync, readFileSync } from "node:fs";
import sharp from "sharp";
const folder = process.env.SEMIO_CARD_SVG!;
const names = readdirSync(folder).filter((name) => name.startsWith("model ") && name.endsWith(".svg")).sort();
const cells = await Promise.all(names.map(async (name, index) => {
  const picture = await sharp(readFileSync(`${folder}/${name}`), { density: 144 }).flatten({ background: "white" }).png().toBuffer();
  const title = Buffer.from(`<svg width="480" height="24"><text x="8" y="17" font-size="15" font-family="Helvetica">${name.slice(6, -4)}</text></svg>`);
  const cell = await sharp({ create: { width: 480, height: 384, channels: 3, background: "white" } }).composite([{ input: title, top: 0, left: 0 }, { input: picture, top: 24, left: 0 }, { input: Buffer.from('<svg width="480" height="384"><rect width="480" height="384" fill="none" stroke="#f0a" stroke-width="1"/></svg>'), top: 0, left: 0 }]).png().toBuffer();
  return { input: cell, left: (index % 3) * 480, top: Math.floor(index / 3) * 384 };
}));
await sharp({ create: { width: 1440, height: Math.ceil(names.length / 3) * 384, channels: 3, background: "white" } }).composite(cells).png().toFile(`${folder}/sheet.png`);
