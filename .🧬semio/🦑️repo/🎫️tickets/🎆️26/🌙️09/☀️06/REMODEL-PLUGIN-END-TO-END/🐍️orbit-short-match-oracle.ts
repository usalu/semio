/**
 * 🔮️ Independent single-precision reimplementation of the reconstruction run's ORB detection,
 * rBRIEF description and brute-force matching over the committed synthetic orbit PNGs.
 * Usage: bun <this file> [frameCount=8]
 * Keypoint orientation rounds a double-precision atan2 to single precision; `ATAN2=libm` calls the
 * host C library's `atan2f` instead (macOS or glibc), which is what a native `f32::atan2` links.
 */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { inflateSync } from "node:zlib";
import { dlopen, FFIType } from "bun:ffi";

const f = Math.fround;
const atan2f: (y: number, x: number) => number =
  process.env.ATAN2 === "libm"
    ? dlopen(process.platform === "darwin" ? "libSystem.B.dylib" : "libm.so.6", { atan2f: { args: [FFIType.f32, FFIType.f32], returns: FFIType.f32 } }).symbols.atan2f
    : (y, x) => f(Math.atan2(y, x));
const assets = join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🖼️assets");

type Gray = { w: number; h: number; d: Float32Array };
const gray = (w: number, h: number): Gray => ({ w, h, d: new Float32Array(w * h) });

/** 🖼️ Decodes a non-interlaced 8-bit PNG into BT.601 luma in `[0, 1]`. */
function decodeLuma(bytes: Buffer): Gray {
  let at = 8, w = 0, h = 0, channels = 0;
  const idat: Buffer[] = [];
  while (at < bytes.length) {
    const length = bytes.readUInt32BE(at);
    const type = bytes.toString("latin1", at + 4, at + 8);
    const data = bytes.subarray(at + 8, at + 8 + length);
    if (type === "IHDR") {
      w = data.readUInt32BE(0);
      h = data.readUInt32BE(4);
      channels = ({ 0: 1, 2: 3, 4: 2, 6: 4 } as Record<number, number>)[data[9]!]!;
      if (data[8] !== 8 || data[12] !== 0 || !channels) throw new Error("unsupported PNG");
    }
    if (type === "IDAT") idat.push(data);
    at += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(idat)), stride = w * channels, px = new Uint8Array(h * stride);
  for (let y = 0; y < h; y++) {
    const filter = raw[y * (stride + 1)]!;
    for (let x = 0; x < stride; x++) {
      const a = x >= channels ? px[y * stride + x - channels]! : 0;
      const b = y ? px[(y - 1) * stride + x]! : 0;
      const c = y && x >= channels ? px[(y - 1) * stride + x - channels]! : 0;
      const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
      const predictor = [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][filter]!;
      px[y * stride + x] = (raw[y * (stride + 1) + 1 + x]! + predictor) & 255;
    }
  }
  const out = gray(w, h);
  for (let i = 0; i < w * h; i++) {
    const r = px[i * channels]!, g = channels < 3 ? r : px[i * channels + 1]!, b = channels < 3 ? r : px[i * channels + 2]!;
    out.d[i] = f(f(f(f(f(0.299) * r) + f(f(0.587) * g)) + f(f(0.114) * b)) / 255);
  }
  return out;
}

const mirror = (i: number, n: number): number => {
  for (;;) {
    if (i < 0) i = -1 - i;
    else if (i >= n) i = 2 * n - 1 - i;
    else return i;
  }
};

/** 🌀️ Normalized Gaussian kernel of radius `ceil(3 sigma)`. */
function kernel(sigma: number): Float32Array {
  const radius = Math.ceil(f(3 * sigma)), scale = f(-0.5 / f(sigma * sigma));
  const k = new Float32Array(2 * radius + 1);
  let total = 0;
  for (let i = -radius; i <= radius; i++) {
    k[i + radius] = f(Math.exp(f(i * i * scale)));
    total = f(total + k[i + radius]!);
  }
  return k.map((v) => f(v / total));
}

/** 🌫️ Separable blur with half-sample mirror padding. */
function blur(img: Gray, sigma: number): Gray {
  const k = kernel(sigma), r = k.length >> 1;
  let source = img;
  for (const [dx, dy] of [[1, 0], [0, 1]] as const) {
    const out = gray(img.w, img.h);
    for (let y = 0; y < img.h; y++)
      for (let x = 0; x < img.w; x++) {
        let acc = 0;
        for (let i = 0; i < k.length; i++) acc = f(acc + f(k[i]! * source.d[mirror(y + dy * (i - r), img.h) * img.w + mirror(x + dx * (i - r), img.w)]!));
        out.d[y * img.w + x] = acc;
      }
    source = out;
  }
  return source;
}

function half(img: Gray): Gray {
  const out = gray(Math.ceil(img.w / 2), Math.ceil(img.h / 2));
  const at = (x: number, y: number) => img.d[Math.min(y, img.h - 1) * img.w + Math.min(x, img.w - 1)]!;
  for (let y = 0; y < out.h; y++)
    for (let x = 0; x < out.w; x++) out.d[y * out.w + x] = f(0.25 * f(f(f(at(2 * x, 2 * y) + at(2 * x + 1, 2 * y)) + at(2 * x, 2 * y + 1)) + at(2 * x + 1, 2 * y + 1)));
  return out;
}

function harris(img: Gray): Float32Array {
  const xx = gray(img.w, img.h), yy = gray(img.w, img.h), xy = gray(img.w, img.h);
  for (let y = 0; y < img.h; y++)
    for (let x = 0; x < img.w; x++) {
      const p = (dx: number, dy: number) => img.d[mirror(y + dy, img.h) * img.w + mirror(x + dx, img.w)]!;
      const scharr = (a: number, b: number, c: number) => f(f(f(f(3 * a) + f(10 * b)) + f(3 * c)) / 32);
      const gx = scharr(f(p(1, -1) - p(-1, -1)), f(p(1, 0) - p(-1, 0)), f(p(1, 1) - p(-1, 1)));
      const gy = scharr(f(p(-1, 1) - p(-1, -1)), f(p(0, 1) - p(0, -1)), f(p(1, 1) - p(1, -1)));
      const i = y * img.w + x;
      xx.d[i] = f(gx * gx);
      yy.d[i] = f(gy * gy);
      xy.d[i] = f(gx * gy);
    }
  const [a, d, b] = [xx, yy, xy].map((g) => blur(g, 1.5).d) as [Float32Array, Float32Array, Float32Array];
  return a.map((v, i) => {
    const det = f(f(v * d[i]!) - f(b[i]! * b[i]!)), trace = f(v + d[i]!);
    return f(det - f(f(f(0.04) * trace) * trace));
  });
}

const circle = [[0, -3], [1, -3], [2, -2], [3, -1], [3, 0], [3, 1], [2, 2], [1, 3], [0, 3], [-1, 3], [-2, 2], [-3, 1], [-3, 0], [-3, -1], [-2, -2], [-1, -3]] as const;

/** 🟢️ FAST-9 corner test at threshold 0.08. */
function isCorner(img: Gray, x: number, y: number): boolean {
  const c = img.d[y * img.w + x]!, hi = f(c + f(0.08)), lo = f(c - f(0.08));
  const signs = circle.map(([dx, dy]) => {
    const v = img.d[(y + dy) * img.w + x + dx]!;
    return v > hi ? 1 : v < lo ? -1 : 0;
  });
  return signs.some((s, start) => s !== 0 && Array.from({ length: 9 }, (_, k) => signs[(start + k) % 16]).every((v) => v === s));
}

type Point = { x: number; y: number; level: number; score: number; angle: number };

function candidates(img: Gray, level: number): Point[] {
  const score = harris(img), grid = new Float32Array(img.w * img.h), corners: Point[] = [], kept: Point[] = [];
  for (let y = 3; y < img.h - 3; y++)
    for (let x = 3; x < img.w - 3; x++)
      if (isCorner(img, x, y) && score[y * img.w + x]! > 0) {
        grid[y * img.w + x] = score[y * img.w + x]!;
        corners.push({ x, y, level, score: score[y * img.w + x]!, angle: 0 });
      }
  for (const c of corners) {
    let suppressed = false;
    for (let dy = -3; dy <= 3 && !suppressed; dy++)
      for (let dx = -3; dx <= 3; dx++) {
        const gx = c.x + dx, gy = c.y + dy;
        if (gx < 0 || gx >= img.w || gy < 0 || gy >= img.h || (!dx && !dy)) continue;
        const other = grid[gy * img.w + gx]!;
        if (other > c.score || (other === c.score && (dy < 0 || (dy === 0 && dx < 0)))) {
          suppressed = true;
          break;
        }
      }
    if (!suppressed) kept.push(c);
  }
  return kept;
}

function sample(img: Gray, x: number, y: number): number {
  const xf = Math.min(Math.max(x, 0), img.w - 1), yf = Math.min(Math.max(y, 0), img.h - 1);
  const x0 = Math.floor(xf), y0 = Math.floor(yf), x1 = Math.min(x0 + 1, img.w - 1), y1 = Math.min(y0 + 1, img.h - 1);
  const fx = f(xf - x0), fy = f(yf - y0);
  const row = (r: number) => f(f(img.d[r * img.w + x0]! * f(1 - fx)) + f(img.d[r * img.w + x1]! * fx));
  return f(f(row(y0) * f(1 - fy)) + f(row(y1) * fy));
}

function orientation(img: Gray, cx: number, cy: number): number {
  let m10 = 0, m01 = 0;
  for (let dy = -9; dy <= 9; dy++)
    for (let dx = -9; dx <= 9; dx++) {
      if (dx * dx + dy * dy > 81) continue;
      const v = sample(img, f(cx + dx), f(cy + dy));
      m10 = f(m10 + f(dx * v));
      m01 = f(m01 + f(dy * v));
    }
  return atan2f(m01, m10);
}

/** 🎯️ Three-level detection with grid-bucketed top-k spread toward `target` keypoints. */
function detect(base: Gray, target: number): { levels: Gray[]; points: Point[] } {
  const levels = [base];
  while (levels.length < 3) levels.push(half(blur(levels[levels.length - 1]!, 1)));
  const total = levels.reduce((s, l) => s + l.w * l.h, 0);
  const points = levels.flatMap((img, level) => {
    const want = Math.round(((img.w * img.h) / total) * target), cellsX = Math.ceil(img.w / 24);
    const perCell = Math.ceil(want / (cellsX * Math.ceil(img.h / 24)));
    const buckets = new Map<number, Point[]>();
    for (const p of candidates(img, level)) {
      const key = Math.floor(p.y / 24) * cellsX + Math.floor(p.x / 24);
      buckets.set(key, [...(buckets.get(key) ?? []), p]);
    }
    const spread = [...buckets.keys()].sort((a, b) => a - b).flatMap((k) => buckets.get(k)!.sort((a, b) => b.score - a.score).slice(0, perCell));
    return spread.sort((a, b) => b.score - a.score).slice(0, want);
  });
  for (const p of points) p.angle = orientation(levels[p.level]!, p.x, p.y);
  return { levels, points };
}

/** 🎲️ SplitMix64-seeded xoshiro256** drawing uniform integers in `[0, range)`. */
function rng(seed: bigint): (range: bigint) => number {
  const u = (v: bigint) => BigInt.asUintN(64, v), rotl = (v: bigint, k: bigint) => u((v << k) | (v >> (64n - k)));
  let mix = seed;
  const s = Array.from({ length: 4 }, () => {
    mix = u(mix + 0x9e3779b97f4a7c15n);
    let z = mix;
    z = u((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n);
    z = u((z ^ (z >> 27n)) * 0x94d049bb133111ebn);
    return z ^ (z >> 31n);
  });
  return (range) => {
    const max = (1n << 64n) - 1n, limit = max - (max % range);
    for (;;) {
      const result = u(rotl(u(s[1]! * 5n), 7n) * 9n), t = u(s[1]! << 17n);
      s[2] ^= s[0]!; s[3] ^= s[1]!; s[1] ^= s[2]!; s[0] ^= s[3]!; s[2] ^= t; s[3] = rotl(s[3]!, 45n);
      if (result < limit) return Number(result % range);
    }
  };
}

const draw = rng(0xb817ed0b5d3ec0den);
const pattern = Array.from({ length: 256 }, () => Array.from({ length: 4 }, () => draw(31n) - 15) as [number, number, number, number]);

function describe(img: Gray, p: Point): Uint32Array {
  const sin = f(Math.sin(p.angle)), cos = f(Math.cos(p.angle)), patch = gray(31, 31);
  for (let dy = -15; dy <= 15; dy++)
    for (let dx = -15; dx <= 15; dx++) patch.d[(dy + 15) * 31 + dx + 15] = sample(img, f(f(p.x + f(dx * cos)) - f(dy * sin)), f(f(p.y + f(dx * sin)) + f(dy * cos)));
  const smooth = blur(patch, f(1.2)), words = new Uint32Array(8);
  pattern.forEach(([ax, ay, bx, by], bit) => {
    if (smooth.d[(ay + 15) * 31 + ax + 15]! < smooth.d[(by + 15) * 31 + bx + 15]!) words[bit >> 5]! |= 1 << (bit & 31);
  });
  return words;
}

const popcount = (v: number) => {
  v -= (v >>> 1) & 0x55555555;
  v = (v & 0x33333333) + ((v >>> 2) & 0x33333333);
  return (((v + (v >>> 4)) & 0x0f0f0f0f) * 0x01010101) >>> 24;
};
const hamming = (a: Uint32Array, b: Uint32Array) => a.reduce((s, v, i) => s + popcount(v ^ b[i]!), 0);

/** 🔗️ Ratio 0.85 and cross-check verdict totals over `pairs`. */
function match(frames: Uint32Array[][], pairs: [number, number][]) {
  const totals = { queries: 0, accepted: 0, ratioRejected: 0, crossRejected: 0 };
  const ratio = f(0.85);
  for (const [i, j] of pairs) {
    const a = frames[i]!, b = frames[j]!, distance = a.map((x) => b.map((y) => hamming(x, y)));
    a.forEach((_, query) => {
      totals.queries++;
      let best = 1e9, second = 1e9, index = -1;
      distance[query]!.forEach((d, c) => {
        if (d < best) [second, best, index] = [best, d, c];
        else if (d < second) second = d;
      });
      if (!(second === 1e9 || best < f(ratio * second))) return void totals.ratioRejected++;
      let back = 1e9, backIndex = -1;
      for (let c = 0; c < a.length; c++) if (distance[c]![index]! < back) [back, backIndex] = [distance[c]![index]!, c];
      if (backIndex === query) totals.accepted++;
      else totals.crossRejected++;
    });
  }
  return totals;
}

const count = Number(process.argv[2] ?? 8);
const files = readdirSync(assets).filter((n) => /frame-\d+\.png$/.test(n)).sort().slice(0, count);
const frames = files.map((name) => {
  const { levels, points } = detect(decodeLuma(readFileSync(join(assets, name))), Math.min(600, 512));
  return points.map((p) => describe(levels[p.level]!, p));
});
const pairs: [number, number][] = [];
for (let i = 0; i < count; i++) for (let j = i + 1; j <= Math.min(i + 3, count - 1); j++) pairs.push([i, j]);
const stride = Math.max(Math.ceil((count - 3) / 24), 2);
for (let i = 0; i < count; i++) for (let j = i + 4; j < count; j++) if ((j - i) % stride === 0) pairs.push([i, j]);
console.log(JSON.stringify({ frames: count, keypoints: frames.reduce((s, d) => s + d.length, 0), pairs: pairs.length, ...match(frames, pairs) }));
