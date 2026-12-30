/** ✂️ crop.mjs <in.png> <out.png> <x> <y> <w> <h> [zoom]: a part of a proof sheet (shares 0..1 of the picture) enlarged, to look at details. */
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [input, output, x, y, w, h, zoom = "2"] = process.argv.slice(2);
const meta = await sharp(input).metadata();
const box = { left: Math.round(x * meta.width), top: Math.round(y * meta.height), width: Math.round(w * meta.width), height: Math.round(h * meta.height) };
await sharp(input).extract(box).resize({ width: Math.round(box.width * zoom) }).png().toFile(output);
