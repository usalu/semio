/** ✂️ A part of a sheet, enlarged: `node crop.mjs <in.png> <out.png> <left> <top> <width> <height> [zoom]`. */
import { createRequire } from "node:module";
const sharp = createRequire("/Users/ueli/Documents/semio/package.json")("sharp");
const [input, output, left, top, width, height, zoom = "2"] = process.argv.slice(2);
await sharp(input).extract({ left: +left, top: +top, width: +width, height: +height }).resize({ width: Math.round(+width * +zoom), kernel: "lanczos3" }).png().toFile(output);
