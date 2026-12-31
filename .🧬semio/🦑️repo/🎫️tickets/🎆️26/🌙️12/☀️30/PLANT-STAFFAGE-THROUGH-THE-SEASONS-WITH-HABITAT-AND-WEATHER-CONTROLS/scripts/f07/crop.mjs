import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [src, out, l, t, w, h, z = "3"] = process.argv.slice(2);
await sharp(src).extract({ left: +l, top: +t, width: +w, height: +h }).resize({ width: Math.round(+w * +z), kernel: "lanczos3" }).png().toFile(out);
