/** 📸️ Renders the site's sample capture: our own scene (a speckled stone figure with a raised arm on a wooden table in a printed room), ray cast from a ring of cameras, one JPEG per camera.
 * Usage (repo root): bun <this file> <output folder> [count] [width] */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

const sharp = createRequire(resolve("package.json"))("sharp");
const [out, countText = "24", widthText = "800"] = process.argv.slice(2);
if (!out) throw new Error("usage: sample-photos.ts <output folder> [count] [width]");
const COUNT = Number(countText), W = Number(widthText), H = (W * 3) / 4, FOCAL = 0.82 * W, SUB = 2;

type V = [number, number, number];
const add = (a: V, b: V): V => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V, s: number): V => [a[0] * s, a[1] * s, a[2] * s];
const dot = (a: V, b: V): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const len = (a: V): number => Math.hypot(a[0], a[1], a[2]);
const norm = (a: V): V => mul(a, 1 / len(a));
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

const hash = (x: number, y: number, z: number): number => {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1440662683)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
};
const noise = (x: number, y: number, z: number): number => {
  const xi = Math.floor(x), yi = Math.floor(y), zi = Math.floor(z);
  const fade = (t: number): number => t * t * (3 - 2 * t);
  const u = fade(x - xi), v = fade(y - yi), w = fade(z - zi);
  const mix = (a: number, b: number, t: number): number => a + (b - a) * t;
  return mix(
    mix(mix(hash(xi, yi, zi), hash(xi + 1, yi, zi), u), mix(hash(xi, yi + 1, zi), hash(xi + 1, yi + 1, zi), u), v),
    mix(mix(hash(xi, yi, zi + 1), hash(xi + 1, yi, zi + 1), u), mix(hash(xi, yi + 1, zi + 1), hash(xi + 1, yi + 1, zi + 1), u), v),
    w,
  );
};

const capsule = (p: V, a: V, b: V, r: number): number => {
  const pa = sub(p, a), ba = sub(b, a), t = Math.max(0, Math.min(1, dot(pa, ba) / dot(ba, ba)));
  return len(sub(pa, mul(ba, t))) - r;
};
const roundedBox = (p: V, c: V, half: V, r: number): number => {
  const q: V = [Math.abs(p[0] - c[0]) - half[0] + r, Math.abs(p[1] - c[1]) - half[1] + r, Math.abs(p[2] - c[2]) - half[2] + r];
  return len([Math.max(q[0], 0), Math.max(q[1], 0), Math.max(q[2], 0)]) + Math.min(Math.max(q[0], q[1], q[2]), 0) - r;
};
const blend = (a: number, b: number, k: number): number => {
  const h = Math.max(k - Math.abs(a - b), 0) / k;
  return Math.min(a, b) - h * h * k * 0.25;
};
const figure = (p: V): number => {
  let d = capsule(p, [-0.13, 0.18, 0], [-0.1, 0.46, 0], 0.085);
  d = blend(d, capsule(p, [0.13, 0.18, 0.05], [0.1, 0.46, 0], 0.085), 0.05);
  d = blend(d, capsule(p, [0, 0.52, 0], [0, 0.76, 0.01], 0.17), 0.12);
  d = blend(d, capsule(p, [0, 0.82, 0], [0, 0.96, 0.02], 0.15), 0.08);
  d = blend(d, len(sub(p, [0, 1.17, 0.03])) - 0.135, 0.06);
  d = blend(d, capsule(p, [-0.14, 0.93, 0], [-0.3, 0.7, 0.07], 0.07), 0.07);
  d = blend(d, capsule(p, [-0.3, 0.7, 0.07], [-0.32, 0.48, 0.2], 0.06), 0.03);
  d = blend(d, capsule(p, [0.14, 0.93, 0], [0.34, 1.0, 0.06], 0.07), 0.07);
  d = blend(d, capsule(p, [0.34, 1.0, 0.06], [0.45, 1.19, 0.1], 0.06), 0.03);
  d = blend(d, len(sub(p, [0.46, 1.22, 0.11])) - 0.08, 0.03);
  return blend(d, roundedBox(p, [0, 0.1, 0], [0.34, 0.1, 0.26], 0.025), 0.04);
};
const BOUND_CENTER: V = [0, 0.65, 0], BOUND_RADIUS = 0.85;

const props: readonly Readonly<{ c: V; r: number; color: V }>[] = [
  { c: [0.85, 0.11, -0.45], r: 0.11, color: [86, 48, 140] },
  { c: [-0.82, 0.09, -0.55], r: 0.09, color: [46, 150, 70] },
  { c: [-0.7, 0.07, 0.72], r: 0.07, color: [60, 170, 150] },
  { c: [0.78, 0.1, 0.66], r: 0.1, color: [170, 60, 50] },
  { c: [0.05, 0.08, -0.95], r: 0.08, color: [190, 150, 40] },
  { c: [-1.05, 0.12, 0.1], r: 0.12, color: [50, 70, 180] },
];

const LIGHT = norm([0.4, 0.85, 0.35]);
const shade = (color: V, normal: V): V => mul(color, 0.55 + 0.5 * Math.max(0, dot(normal, LIGHT)));

const stone = (p: V): V => {
  const coarse = noise(p[0] * 38, p[1] * 38, p[2] * 38), fine = noise(p[0] * 90 + 7, p[1] * 90, p[2] * 90), broad = noise(p[0] * 7, p[1] * 7, p[2] * 7);
  const base = 112 + 46 * (broad - 0.5) + 60 * (fine - 0.5);
  const value = coarse > 0.66 ? base + 68 : coarse < 0.34 ? base - 62 : base;
  return [value * 1.04, value, value * 0.92];
};
const speckle = (p: V, color: V): V => mul(color, 0.6 + 0.55 * noise(p[0] * 45, p[1] * 45, p[2] * 45) + 0.35 * noise(p[0] * 110, p[1] * 110, p[2] * 110));
const wood = (p: V): V => {
  const grain = noise(p[0] * 2.2 + 1.5 * noise(p[0] * 3, 0, p[2] * 3), 3, p[2] * 26), fine = noise(p[0] * 40, 1, p[2] * 90), knot = noise(p[0] * 14, 2, p[2] * 14);
  return mul([188, 122, 66], 0.35 + 0.65 * grain + 0.4 * fine + 0.2 * knot);
};
const concrete = (u: number, v: number): V => {
  const value = 120 + 70 * (noise(u * 3, v * 3, 11) - 0.5) + 50 * (noise(u * 24, v * 24, 5) - 0.5);
  return [value, value * 0.98, value * 0.95];
};
const wall = (u: number, v: number, seed: number): V => {
  const cu = Math.floor(u / 0.62), cv = Math.floor(v / 0.62), lu = u / 0.62 - cu, lv = v / 0.62 - cv;
  if (hash(cu, cv, seed) > 0.38 && lu > 0.16 && lu < 0.86 && lv > 0.16 && lv < 0.86) {
    const pu = Math.floor(((lu - 0.16) / 0.7) * 6), pv = Math.floor(((lv - 0.16) / 0.7) * 6), key = seed * 97 + cu * 13 + cv;
    return [40 + 190 * hash(pu, pv, key), 40 + 190 * hash(pu, pv, key + 1), 40 + 190 * hash(pu, pv, key + 2)];
  }
  return concrete(u + seed * 3, v);
};

const ROOM = 3.6, FLOOR = -0.75, CEILING = 3.4, TABLE = 1.35;
const trace = (o: V, d: V): V => {
  let best = Infinity, color: V = [0, 0, 0];
  const room = (axis: 0 | 1 | 2, at: number, paint: (p: V) => V): void => {
    const t = (at - o[axis]) / d[axis];
    if (t <= 0 || t >= best) return;
    best = t;
    color = paint(add(o, mul(d, t)));
  };
  if (d[0] !== 0) room(0, d[0] > 0 ? ROOM : -ROOM, (p) => wall(p[2], p[1], d[0] > 0 ? 1 : 2));
  if (d[2] !== 0) room(2, d[2] > 0 ? ROOM : -ROOM, (p) => wall(p[0], p[1], d[2] > 0 ? 3 : 4));
  if (d[1] !== 0) room(1, d[1] > 0 ? CEILING : FLOOR, (p) => concrete(p[0], p[2]));
  if (d[1] < 0) {
    const t = -o[1] / d[1], p = add(o, mul(d, t));
    if (t > 0 && t < best && Math.abs(p[0]) <= TABLE && Math.abs(p[2]) <= TABLE) {
      best = t;
      color = wood(p);
    }
  }
  for (const prop of props) {
    const oc = sub(o, prop.c), b = dot(oc, d), h = b * b - dot(oc, oc) + prop.r * prop.r;
    if (h <= 0) continue;
    const t = -b - Math.sqrt(h);
    if (t > 0 && t < best) {
      best = t;
      const p = add(o, mul(d, t));
      color = shade(speckle(p, prop.color), norm(sub(p, prop.c)));
    }
  }
  const oc = sub(o, BOUND_CENTER), b = dot(oc, d), h = b * b - dot(oc, oc) + BOUND_RADIUS * BOUND_RADIUS;
  if (h > 0) {
    let t = Math.max(0, -b - Math.sqrt(h));
    const end = Math.min(best, -b + Math.sqrt(h));
    for (let step = 0; step < 200 && t < end; step++) {
      const p = add(o, mul(d, t)), distance = figure(p);
      if (distance < 0.0006) {
        const e = 0.001;
        const normal = norm([figure(add(p, [e, 0, 0])) - figure(sub(p, [e, 0, 0])), figure(add(p, [0, e, 0])) - figure(sub(p, [0, e, 0])), figure(add(p, [0, 0, e])) - figure(sub(p, [0, 0, e]))]);
        return shade(stone(p), normal);
      }
      t += distance * 0.9;
    }
  }
  return color;
};

mkdirSync(out, { recursive: true });
for (let index = 0; index < COUNT; index++) {
  const angle = (2 * Math.PI * index) / COUNT;
  const radius = 2.15 + 0.2 * Math.sin(3 * angle), height = 1.45 + 0.3 * Math.sin(2 * angle + 1);
  const eye: V = [radius * Math.sin(angle), height, radius * Math.cos(angle)], target: V = [0, 0.6, 0];
  const forward = norm(sub(target, eye)), right = norm(cross(forward, [0, 1, 0])), down = cross(forward, right);
  const pixels = Buffer.alloc(W * H * 3);
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      let sum: V = [0, 0, 0];
      for (let j = 0; j < SUB; j++)
        for (let i = 0; i < SUB; i++) {
          const px = (x + (i + 0.5) / SUB - W / 2) / FOCAL, py = (y + (j + 0.5) / SUB - H / 2) / FOCAL;
          sum = add(sum, trace(eye, norm(add(forward, add(mul(right, px), mul(down, py))))));
        }
      for (let c = 0; c < 3; c++) pixels[(y * W + x) * 3 + c] = Math.max(0, Math.min(255, Math.round(sum[c]! / (SUB * SUB))));
    }
  const name = `figure-${String(index).padStart(2, "0")}.jpg`;
  const info = await sharp(pixels, { raw: { width: W, height: H, channels: 3 } }).jpeg({ quality: 82 }).toFile(join(out, name));
  console.log(name, info.size);
}
