/** [DEBUG] Compares the before and after PDFs of one drawing as MuPDF rasterises them: mean luminance and the worst 1 mm square. Usage: bun rasters.ts <before.pdf> <after.pdf> <pixels-per-mm> */
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { renderPdf } = await import(`${R}/🧪️tests/🧰️support/🐍️.ts`);
const [a, b, ppm] = process.argv.slice(2) as [string, string, string];
const p = Number(ppm);
const x: any = renderPdf(a, p * 25.4);
const y: any = renderPdf(b, p * 25.4);
const lin = (c: number) => ((c /= 255) <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const lum = (img: any, i: number) => 0.2126 * lin(img.data[i * 3]) + 0.7152 * lin(img.data[i * 3 + 1]) + 0.0722 * lin(img.data[i * 3 + 2]);
const w = Math.min(x.width, y.width), h = Math.min(x.height, y.height);
let mx = 0, my = 0, abs = 0, worst = 0;
const block = Math.max(1, Math.round(p));
for (let y0 = 0; y0 + block <= h; y0 += block) for (let x0 = 0; x0 + block <= w; x0 += block) {
  let d = 0;
  for (let yy = y0; yy < y0 + block; yy++) for (let xx = x0; xx < x0 + block; xx++) { const l1 = lum(x, yy * x.width + xx), l2 = lum(y, yy * y.width + xx); mx += l1; my += l2; abs += Math.abs(l1 - l2); d += l1 - l2; }
  worst = Math.max(worst, Math.abs(d / (block * block)));
}
console.log(JSON.stringify({ size: [x.width, x.height, y.width, y.height], meanBefore: +(mx / (w * h)).toFixed(5), meanAfter: +(my / (w * h)).toFixed(5), meanAbsPixelDiff: +(abs / (w * h)).toFixed(5), worstMmSquareDiff: +worst.toFixed(4) }));
