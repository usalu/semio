/** 🪟️ Independent check of the patch alignment fixture: affine Lucas-Kanade with gain and bias solved with mathjs, over the same analytic views.
 * Usage (repo root): bun <this file> */
import { readFileSync } from "node:fs";
import { lusolve } from "mathjs";

const law = JSON.parse(readFileSync("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🌟️feature/🧪️tests/🧫️fixtures/🪟️patch-alignment.json", "utf8"));
const { width, height } = law;
const radius = 11;
const view = (m: number[], t: number[], gain: number, bias: number) =>
  Float32Array.from({ length: width * height }, (_, i) => {
    const px = (i % width) - t[0], py = Math.floor(i / width) - t[1];
    const qx = m[0] * px + m[1] * py, qy = m[2] * px + m[3] * py;
    return gain * (0.5 + law.texture.reduce((s: number, [a, fx, fy, phase]: number[]) => s + a * Math.sin(fx * qx + fy * qy + phase), 0)) + bias;
  });
const sample = (image: Float32Array, x: number, y: number) => {
  const cx = Math.max(0, Math.min(width - 1, x)), cy = Math.max(0, Math.min(height - 1, y));
  const x0 = Math.min(Math.floor(cx), width - 2), y0 = Math.min(Math.floor(cy), height - 2), ax = cx - x0, ay = cy - y0, i = y0 * width + x0;
  return (image[i] * (1 - ax) + image[i + 1] * ax) * (1 - ay) + (image[i + width] * (1 - ax) + image[i + width + 1] * ax) * ay;
};
const offsets = Array.from({ length: (2 * radius + 1) ** 2 }, (_, i) => [(i % (2 * radius + 1)) - radius, Math.floor(i / (2 * radius + 1)) - radius]);
const reference = view([1, 0, 0, 1], [0, 0], 1, 0);
const patch = offsets.map(([dx, dy]) => sample(reference, law.reference[0] + dx, law.reference[1] + dy));

const align = (image: Float32Array, start: number[]): number[] | null => {
  const p = [1, 0, 0, 1, 0, 0, 1, 0];
  for (let iteration = 0; iteration < 30; iteration++) {
    const H = Array.from({ length: 8 }, () => new Array(8).fill(0)), g = new Array(8).fill(0);
    offsets.forEach(([dx, dy], i) => {
      const x = start[0] + p[0] * dx + p[1] * dy + p[4], y = start[1] + p[2] * dx + p[3] * dy + p[5];
      const gx = sample(image, x + 0.5, y) - sample(image, x - 0.5, y), gy = sample(image, x, y + 0.5) - sample(image, x, y - 0.5);
      const J = [gx * dx, gx * dy, gy * dx, gy * dy, gx, gy, -patch[i], -1];
      const r = sample(image, x, y) - p[6] * patch[i] - p[7];
      for (let a = 0; a < 8; a++) {
        g[a] -= J[a] * r;
        for (let b = 0; b < 8; b++) H[a][b] += J[a] * J[b];
      }
    });
    if (H.some((row, a) => row[a] < 1e-9)) return null;
    for (let a = 0; a < 8; a++) H[a][a] += 1e-3 * H[a][a] + 1e-6;
    const step = (lusolve(H, g) as number[][]).map((row) => row[0]);
    step.forEach((d, a) => (p[a] += d));
    if (!(Math.hypot(p[4], p[5]) <= law.reach)) return null;
    if (Math.hypot(step[4], step[5]) < 0.01) break;
  }
  const area = p[0] * p[3] - p[1] * p[2];
  const values = offsets.map(([dx, dy]) => sample(image, start[0] + p[0] * dx + p[1] * dy + p[4], start[1] + p[2] * dx + p[3] * dy + p[5]));
  const mean = (list: number[]) => list.reduce((a, b) => a + b, 0) / list.length;
  const a = mean(patch), b = mean(values);
  const spread = (list: number[], m: number) => list.reduce((s, v) => s + (v - m) ** 2, 0);
  const correlation = patch.reduce((s, v, i) => s + (v - a) * (values[i] - b), 0) / Math.sqrt(spread(patch, a) * spread(values, b));
  return area > 0.3 && area < 3 && correlation >= 0.8 ? [start[0] + p[4], start[1] + p[5]] : null;
};

let failures = 0;
for (const c of law.views) {
  const found = align(view(c.matrix, c.translation, c.gain, c.bias), c.start);
  const error = found && c.expected !== "rejected" ? Math.hypot(found[0] - c.expected[0], found[1] - c.expected[1]) : null;
  const passes = c.expected === "rejected" ? found === null : error !== null && error <= law.tolerancePx;
  failures += passes ? 0 : 1;
  console.log(`${c.name.padEnd(18)} ${found ? found.map((x) => x.toFixed(4)).join(", ") : "rejected"}  ${error === null ? "" : `error ${error.toFixed(4)} px`}  ${passes ? "ok" : "FAIL"}`);
}
process.exit(failures === 0 ? 0 : 1);
