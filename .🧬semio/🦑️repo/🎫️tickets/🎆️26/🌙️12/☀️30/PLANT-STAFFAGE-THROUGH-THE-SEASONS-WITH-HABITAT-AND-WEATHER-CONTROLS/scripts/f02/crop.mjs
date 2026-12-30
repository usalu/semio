/** ✂️ Crop of a picture: `node crop.mjs <in.png> <out.png> <left> <top> <width> <height> [zoom]` (fractions 0..1 of the picture), for reading a part of a sheet at full resolution. */
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [input, output, l, t, w, h, zoom = "1"] = process.argv.slice(2);
const meta = await sharp(input).metadata();
const box = { left: Math.round(l * meta.width), top: Math.round(t * meta.height), width: Math.round(w * meta.width), height: Math.round(h * meta.height) };
await sharp(input).extract(box).resize({ width: Math.round(box.width * zoom) }).png().toFile(output);
console.log(output, box.width * zoom, "x", box.height * zoom);
