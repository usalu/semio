/** ✂️ crop.mjs <out.png> <scale> <in.png:left,top,width,height>… : crops of proof tiles side by side, enlarged, for looking closely. */
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp/lib/index.js";
const [out, k, ...specs] = process.argv.slice(2);
const parts = [];
let x = 0, h = 0;
for (const spec of specs) {
  const [file, box] = spec.split(":");
  let img = sharp(file);
  if (box) { const [left, top, width, height] = box.split(",").map(Number); img = img.extract({ left, top, width, height }); }
  const meta = await img.toBuffer({ resolveWithObject: true });
  const buf = await sharp(meta.data).resize({ width: Math.round(meta.info.width * Number(k)), kernel: "lanczos3" }).png().toBuffer({ resolveWithObject: true });
  parts.push({ input: buf.data, left: x, top: 0 });
  x += buf.info.width + 6; h = Math.max(h, buf.info.height);
}
await sharp({ create: { width: x, height: h, channels: 3, background: "#ffffff" } }).composite(parts).png().toFile(out);
