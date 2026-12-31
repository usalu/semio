/** 🗞️ stack.mjs <out.png> <width> <in.png…>: several sheets one under the other, each scaled to the width, to look at them in one picture. */
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [out, widthText, ...files] = process.argv.slice(2);
const width = Number(widthText);
const parts = [];
for (const file of files) parts.push(await sharp(file).resize({ width }).png().toBuffer({ resolveWithObject: true }));
let top = 0;
const layers = parts.map((part) => { const layer = { input: part.data, left: 0, top }; top += part.info.height + 6; return layer; });
await sharp({ create: { width, height: top, channels: 3, background: "#ffffff" } }).composite(layers).png().toFile(out);
