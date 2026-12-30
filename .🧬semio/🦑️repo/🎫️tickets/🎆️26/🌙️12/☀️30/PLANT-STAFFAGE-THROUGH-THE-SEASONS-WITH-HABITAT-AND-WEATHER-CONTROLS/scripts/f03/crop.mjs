// crop.mjs <in.png> <out.png> <x> <y> <w> <h> [zoom]: a part of a sheet, enlarged, to look at closely.
import sharp from "sharp";
const [input, output, x, y, w, h, zoom = "2"] = process.argv.slice(2);
await sharp(input).extract({ left: +x, top: +y, width: +w, height: +h }).resize({ width: Math.round(+w * +zoom), kernel: "lanczos3" }).png().toFile(output);
