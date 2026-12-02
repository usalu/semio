/** ✂️ Crops and enlarges a region of a PNG (sharp) to look closely at a verification sheet. bun crop.ts <in.png> <out.png> <left> <top> <width> <height> */
import sharp from "../../../../../../../../../node_modules/sharp/lib/index.js";
const [f, o, l, t, w, h] = process.argv.slice(2);
await sharp(f).extract({ left: Number(l), top: Number(t), width: Number(w), height: Number(h) }).resize({ width: 1100, kernel: "nearest" }).toFile(o!);
console.log(o);
