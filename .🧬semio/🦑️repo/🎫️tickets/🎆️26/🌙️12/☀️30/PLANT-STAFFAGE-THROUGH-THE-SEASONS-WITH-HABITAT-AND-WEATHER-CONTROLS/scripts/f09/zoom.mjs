// 🔍️ Crops the same box out of several proof tiles and joins them in a row: zoom.mjs <asset> <out.png> x0 y0 x1 y1 <scale> <tile…> (fractions of width and height; tile names without .png)
import { createRequire } from "node:module";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const sharp = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/")("sharp");
const T = join(dirname(fileURLToPath(import.meta.url)), "../..");
const [asset, output, x0, y0, x1, y1, k, ...names] = process.argv.slice(2);
const parts = [];
let left = 0, tall = 0;
for (const name of names) {
  const input = join(T, "🗑️generated/proof/tiles", asset, `${name}.png`);
  const { width, height } = await sharp(input).metadata();
  const box = { left: Math.round(x0 * width), top: Math.round(y0 * height), width: Math.round((x1 - x0) * width), height: Math.round((y1 - y0) * height) };
  const buffer = await sharp(input).extract(box).resize(Math.round(box.width * k), null, { kernel: "lanczos3" }).png().toBuffer();
  const meta = await sharp(buffer).metadata();
  parts.push({ input: buffer, left, top: 0 });
  left += meta.width + 6; tall = Math.max(tall, meta.height);
}
await sharp({ create: { width: left, height: tall, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(join(T, "🗑️generated/f09", output));
console.log(left, tall);
