// 🗂️ Stacks several sheets, each scaled to the same width, into one picture: stack.mjs <out.png> <width> <sheet.png…>
import { createRequire } from "node:module";
const sharp = createRequire("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/")("sharp");
const [output, width, ...inputs] = process.argv.slice(2);
const parts = [];
let top = 0;
for (const input of inputs) {
  const buffer = await sharp(input, { limitInputPixels: false }).resize(Number(width)).png().toBuffer();
  parts.push({ input: buffer, left: 0, top });
  top += (await sharp(buffer).metadata()).height + 8;
}
await sharp({ create: { width: Number(width), height: top, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(output);
console.log(width, top);
