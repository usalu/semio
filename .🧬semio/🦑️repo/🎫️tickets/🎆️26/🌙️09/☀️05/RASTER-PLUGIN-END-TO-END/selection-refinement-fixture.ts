import sharp from "sharp";
import { writeFileSync } from "node:fs";
type Op = "grow" | "shrink" | "feather";
function refine(src: Uint8Array, W: number, H: number, op: Op, r: number) {
  let l = W, t = H, rr = 0, b = 0;
  src.forEach((v, i) => { if (v) { l = Math.min(l, i % W); rr = Math.max(rr, i % W + 1); t = Math.min(t, i / W | 0); b = Math.max(b, (i / W | 0) + 1); } });
  const reach = (Math.max(r, 1) - 1) >> 1, margin = op === "grow" ? r : op === "shrink" ? 1 : 3 * (reach + 1), passes = op === "feather" ? 6 : 2;
  l -= margin; t -= margin; rr += margin; b += margin;
  if (op !== "feather") { l = Math.max(0, l); t = Math.max(0, t); rr = Math.min(W, rr); b = Math.min(H, b); }
  const C = rr - l, R = b - t, x0 = (i: number) => l + i % C, y0 = (i: number) => t + (i / C | 0);
  const plane = Array.from({ length: C * R }, (_, i) => src[Math.min(H - 1, Math.max(0, y0(i))) * W + Math.min(W - 1, Math.max(0, x0(i)))] * 257);
  const n = (2 * reach + 1) * Math.max(0, r * r - 4 * reach * (reach + 1)), d = 2 * (12 * (reach + 1) ** 2 - r * r), alpha = Math.floor((n * 65536 + (d >> 1)) / d);
  for (let p = 0; p < passes; p++) {
    const vertical = p >= passes / 2, lines = vertical ? C : R, len = vertical ? R : C, stride = vertical ? C : 1;
    for (let line = 0; line < lines; line++) {
      const base = vertical ? line : line * C, x = Array.from({ length: len }, (_, i) => plane[base + i * stride]), c = (i: number) => x[Math.min(len - 1, Math.max(0, i))];
      for (let o = 0; o < len; o++) {
        let v: number;
        if (op === "feather") {
          let sum = 0; for (let j = o - reach; j <= o + reach; j++) sum += c(j);
          const den = (2 * reach + 1) * 65536 + 2 * alpha;
          v = Math.floor((sum * 65536 + alpha * (c(o - reach - 1) + c(o + reach + 1)) + Math.floor(den / 2)) / den);
        } else v = Math[op === "grow" ? "max" : "min"](...x.slice(Math.max(0, o - r), o + r + 1));
        plane[base + o * stride] = v;
      }
    }
  }
  const out = src.slice(); plane.forEach((v, i) => { if (x0(i) >= 0 && y0(i) >= 0 && x0(i) < W && y0(i) < H) out[y0(i) * W + x0(i)] = Math.floor((v + 128) / 257); }); return out;
}
const spans = (v: Uint8Array) => { const s: number[][] = []; v.forEach((c, i) => { if (!c) return; const last = s.at(-1); if (last && last[2] === c && last[0] + last[1] === i) last[1]++; else s.push([i, 1, c]); }); return s; };
const W = 24, H = 16, src = new Uint8Array(W * H);
for (let y = 3; y < 12; y++) for (let x = 0; x < 11; x++) src[y * W + x] = x === 10 || y === 3 ? 96 : x === 9 ? 180 : 255;
for (let y = 6; y < 9; y++) src[y * W + 4] = 0;
src[2 * W + 19] = 255; src[13 * W + 17] = 40; src[13 * W + 18] = 210; src[15 * W + 23] = 255;
const cases = ([["grow", 1], ["grow", 3], ["shrink", 1], ["shrink", 2], ["feather", 1], ["feather", 2], ["feather", 4], ["feather", 7]] as [Op, number][]).map(([method, radius]) => ({ method, radius, spans: spans(refine(src, W, H, method, radius)) }));
const colour = { width: 4, height: 3, reference: [200, 40, 40, 255], tolerance: 24, rgba: [200,40,40,255, 0,0,0,0, 224,64,16,255, 225,40,40,255, 10,200,10,255, 190,30,50,231, 200,40,40,230, 200,40,40,0, 176,16,64,255, 255,255,255,255, 200,40,40,255, 199,41,39,254], matched: [] as number[] };
for (let i = 0; i < 12; i++) colour.matched.push(colour.reference.every((v, k) => Math.abs(colour.rgba[i * 4 + k] - v) <= colour.tolerance) ? 255 : 0);
writeFileSync(process.argv[2], `{\n  "width": ${W},\n  "height": ${H},\n  "selection": ${JSON.stringify(spans(src))},\n  "featherTolerance": 6,\n  "cases": [\n${cases.map((c) => "    " + JSON.stringify(c)).join(",\n")}\n  ],\n  "colourRange": ${JSON.stringify(colour)}\n}\n`);
// feather error against libvips Gaussian
const gauss = async (v: Uint8Array, w: number, h: number, sigma: number) => new Uint8Array(await sharp(v, { raw: { width: w, height: h, channels: 1 } }).blur({ sigma, precision: "float", minAmplitude: 0.001 }).toColourspace("b-w").raw().toBuffer());
const err = async (v: Uint8Array, w: number, h: number, r: number) => { const a = refine(v, w, h, "feather", r), g = await gauss(v, w, h, r / 2); let m = 0, s = 0; a.forEach((x, i) => { m = Math.max(m, Math.abs(x - g[i])); s += Math.abs(x - g[i]); }); return [m, +(s / a.length).toFixed(3)]; };
for (const r of [1, 2, 3, 4, 7]) console.log("fixture", r, await err(src, W, H, r));
const big = new Uint8Array(128 * 128); for (let y = 32; y < 96; y++) for (let x = 0; x < 70; x++) big[y * 128 + x] = 255;
for (const r of [1, 2, 4, 8, 9, 16, 32]) console.log("big", r, await err(big, 128, 128, r));
