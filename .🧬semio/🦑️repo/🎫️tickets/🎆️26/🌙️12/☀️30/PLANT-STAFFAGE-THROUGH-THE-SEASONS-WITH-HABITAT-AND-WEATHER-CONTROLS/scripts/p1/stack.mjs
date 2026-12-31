// 🧱️ stack.mjs <out.png> <width> <sheet.png>…: sheets scaled to <width> pixels and stacked into one picture, to look at several five-moment sheets at once.
import sharp from "sharp";
const [out, width, ...sheets] = process.argv.slice(2);
const rows = await Promise.all(sheets.map((s) => sharp(s).resize({ width: +width }).png().toBuffer({ resolveWithObject: true })));
let top = 0;
const layers = rows.map((r) => { const l = { input: r.data, left: 0, top }; top += r.info.height + 4; return l; });
await sharp({ create: { width: +width, height: top, channels: 3, background: "#ffffff" } }).composite(layers).png().toFile(out);
