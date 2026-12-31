/** 🗃️ Contact sheets of the blind pictures, six to a sheet with their numbers only. contact.mjs <pictures folder> <out folder> */
import { mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [pictures, out] = process.argv.slice(2), side = 480, files = readdirSync(pictures).filter((file) => file.endsWith(".png")).sort();
mkdirSync(out, { recursive: true });
for (let at = 0; at < files.length; at += 6) {
  const layers = [];
  for (const [i, file] of files.slice(at, at + 6).entries()) {
    const left = (i % 3) * (side + 10), top = Math.floor(i / 3) * (side + 40);
    layers.push({ input: await sharp(join(pictures, file)).resize(side, side, { fit: "contain", background: "#fff" }).png().toBuffer(), left, top });
    layers.push({ input: Buffer.from(`<svg width="${side}" height="30"><text x="4" y="24" font-size="24" font-family="Helvetica">${file.slice(0, 3)}</text></svg>`), left, top: top + side });
  }
  await sharp({ create: { width: 3 * side + 20, height: 2 * side + 80, channels: 3, background: "#fff" } }).composite(layers).png().toFile(join(out, `sheet-${String(at / 6 + 1).padStart(2, "0")}.png`));
}
console.log(Math.ceil(files.length / 6));
