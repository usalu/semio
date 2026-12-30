/** 🧱️ Stacks pictures top to bottom on white, each scaled to at most 1800 px wide: `node stack.mjs <out.png> <in.png…>`. */
import { createRequire } from "node:module";
const sharp = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/")("sharp");
const [out, ...paths] = process.argv.slice(2);
const pictures = await Promise.all(paths.filter(Boolean).map(async (path) => {
  const { data, info } = await sharp(path, { limitInputPixels: false }).resize({ width: 1800, withoutEnlargement: true }).flatten({ background: "#ffffff" }).png().toBuffer({ resolveWithObject: true });
  return { data, width: info.width, height: info.height };
}));
const width = Math.max(...pictures.map((p) => p.width));
let top = 0;
const layers = pictures.map((p) => ({ input: p.data, left: 0, top: (top += p.height) - p.height }));
await sharp({ create: { width, height: top, channels: 3, background: "#ffffff" } }).composite(layers).png().toFile(out);
console.log(out, width, top);
