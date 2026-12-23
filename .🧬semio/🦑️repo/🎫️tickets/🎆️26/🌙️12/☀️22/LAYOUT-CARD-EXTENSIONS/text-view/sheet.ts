import { readdirSync, readFileSync } from "node:fs";
import sharp from "sharp";

const folder = process.argv[2]!;
const names = readdirSync(folder).filter((name) => name.endsWith(".svg")).sort();
const [width, height, columns] = [720, 510, 3];
const layers = await Promise.all(
  names.map(async (name, index) => {
    const card = await sharp(readFileSync(`${folder}/${name}`), { density: 216 }).resize(720, 480).flatten({ background: "white" }).extend({ top: 1, bottom: 1, left: 1, right: 1, background: "#ef4444" }).resize(716, 478).png().toBuffer();
    const label = Buffer.from(`<svg width="${width}" height="28" xmlns="http://www.w3.org/2000/svg"><text x="4" y="20" font-size="20" font-family="sans-serif">${name.slice(0, -4)}</text></svg>`);
    const left = (index % columns) * width;
    const top = Math.floor(index / columns) * height;
    return [{ input: label, left, top }, { input: card, left, top: top + 28 }];
  }),
);
await sharp({ create: { width: width * columns, height: height * Math.ceil(names.length / columns), channels: 3, background: "#d1d5db" } }).composite(layers.flat()).png().toFile(`${folder}/sheet.png`);
