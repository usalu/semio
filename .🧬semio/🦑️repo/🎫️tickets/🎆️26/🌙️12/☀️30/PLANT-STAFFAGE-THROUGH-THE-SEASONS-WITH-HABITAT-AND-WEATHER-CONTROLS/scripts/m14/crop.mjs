// ✂️ Crops a PNG: crop.mjs <in> <out> x0 y0 x1 y1 (fractions of width and height) [scale]
import { createRequire } from "node:module";
const sharp = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/")("sharp");
const [input, output, ...n] = process.argv.slice(2);
const [x0, y0, x1, y1, k = 1] = n.map(Number);
const { width, height } = await sharp(input, { limitInputPixels: false }).metadata();
const box = { left: Math.round(x0 * width), top: Math.round(y0 * height), width: Math.round((x1 - x0) * width), height: Math.round((y1 - y0) * height) };
await sharp(input, { limitInputPixels: false }).extract(box).resize(Math.round(box.width * k)).toFile(output);
console.log(Math.round(box.width * k), Math.round(box.height * k));
