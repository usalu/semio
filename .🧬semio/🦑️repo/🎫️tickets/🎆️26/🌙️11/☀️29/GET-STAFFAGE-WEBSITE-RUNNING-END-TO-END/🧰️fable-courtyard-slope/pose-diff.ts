/** 🔍️ Compares the 1:100 standard views of courtyard-pool-house closed against `glazing-open` per view and writes enlarged crops of what differs: `bun pose-diff.ts <folder with the two PNGs> <output folder>`. */
import sharp from "/Users/ueli/Documents/semio/node_modules/sharp";
const d = process.argv[2];
const A = `${d}/s100.light-line.en.png`, B = `${d}/s100.light-line.glazing-open.en.png`;
const a = await sharp(A).raw().toBuffer({ resolveWithObject: true }), b = await sharp(B).raw().toBuffer({ resolveWithObject: true });
const { width: w, channels: c } = a.info;
for (const [vx0, vx1, vy1] of [[0, 1000, 480], [1000, 2000, 480], [2000, 3000, 850]]) {
  let x0 = w, y0 = 9999, x1 = -1, y1 = -1, n = 0;
  for (let y = 0; y < vy1; y++) for (let x = vx0; x < vx1; x++) { const i = (y * w + x) * c; if (Math.abs(a.data[i] - b.data[i]) > 24) { n++; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; } }
  console.log(vx0, "diff px", n, "bbox", x0, y0, x1, y1);
  if (n > 0) { const box = { left: x0 - 80, top: y0 - 40, width: x1 - x0 + 160, height: y1 - y0 + 80 };
    for (const [k, f] of [["closed", A], ["open", B]]) await sharp(f).extract(box).resize({ width: 900, kernel: "nearest" }).png().toFile(`${process.argv[3]}/crop-${vx0}-${k}.png`); }
}
