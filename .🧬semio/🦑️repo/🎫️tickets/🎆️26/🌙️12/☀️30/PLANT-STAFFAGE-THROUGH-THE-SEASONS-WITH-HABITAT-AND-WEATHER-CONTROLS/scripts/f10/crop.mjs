// ✂️ crop.mjs <in.png> <out.png> <left> <top> <width> <height> [zoom]: a region of a sheet, enlarged.
import sharp from "sharp";
const [input, output, l, t, w, h, z = "2"] = process.argv.slice(2);
await sharp(input).extract({ left: +l, top: +t, width: +w, height: +h }).resize({ width: Math.round(+w * +z), kernel: "lanczos3" }).png().toFile(output);
