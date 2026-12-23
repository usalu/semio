/** 🔮️ Third-party (mathjs) oracle of the self-calibration fixture: its own Levenberg–Marquardt over poses, points, focal length and radial coefficients with numerical Jacobians, then the covariance of the lens. Pass --write to regenerate observations and expectation. */
import { readFileSync, writeFileSync } from "node:fs";
import { create, all } from "mathjs";

const math = create(all);
const path = process.argv[2];
const fixture = JSON.parse(readFileSync(path, "utf8"));
const write = process.argv.includes("--write");
const { views, points, extent, cameraDistance, raster, noisePx, truth, assumedFocalPx, priorSigma } = fixture;
const [cx, cy] = [raster[0] / 2, raster[1] / 2];

const rotate = (w, p) => {
  const angle = Math.hypot(...w);
  if (angle < 1e-12) return [p[0] + w[1] * p[2] - w[2] * p[1], p[1] + w[2] * p[0] - w[0] * p[2], p[2] + w[0] * p[1] - w[1] * p[0]];
  const k = w.map((v) => v / angle);
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  const cross = [k[1] * p[2] - k[2] * p[1], k[2] * p[0] - k[0] * p[2], k[0] * p[1] - k[1] * p[0]];
  const dot = k[0] * p[0] + k[1] * p[1] + k[2] * p[2];
  return p.map((v, i) => v * c + cross[i] * s + k[i] * dot * (1 - c));
};
const project = ([f, k1, k2], pose, point) => {
  const moved = rotate(pose.slice(0, 3), point).map((v, i) => v + pose[3 + i]);
  const [x, y] = [moved[0] / moved[2], moved[1] / moved[2]];
  const r2 = x * x + y * y;
  const d = 1 + k1 * r2 + k2 * r2 * r2;
  return [f * d * x + cx, f * d * y + cy];
};
const poses = [...Array(views).keys()].map((view) => [view % 2 === 0 ? 0.2 : -0.15, -0.6 + (1.2 * view) / (views - 1), 0, 0, 0, cameraDistance]);
const world = [...Array(points).keys()].map((i) => [((i * 37) % 101) / 101 - 0.5, ((i * 53) % 103) / 103 - 0.5, ((i * 71) % 107) / 107 - 0.5].map((v, axis) => v * extent[axis]));
if (write) {
  let state = 2463534242;
  const uniform = () => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    return ((state >>> 0) + 0.5) / 4294967296;
  };
  const normal = () => Math.sqrt(-2 * Math.log(uniform())) * Math.cos(2 * Math.PI * uniform());
  fixture.observations = poses.map((pose) => world.map((point) => project([truth.focalPx, truth.k1, truth.k2], pose, point).map((v) => Math.fround(v + noisePx * normal()))));
}

const count = 6 * (views - 1) + 3 * points + 3 - 1;
const lensAt = count - 3;
const unpack = (x) => {
  let at = 0;
  const cameras = poses.map((pose, view) => (view === 0 ? pose : pose.map((value, k) => (view === 1 && k === 5 ? value : x[at++]))));
  const cloud = world.map(() => [x[at++], x[at++], x[at++]]);
  return { cameras, cloud, lens: [assumedFocalPx * Math.exp(x[at]), x[at + 1], x[at + 2]] };
};
const columns = (view, point) => {
  const before = (v) => 6 * (v - 1) - (v > 1 ? 1 : 0);
  const pose = view === 0 ? [] : [...Array(view === 1 ? 5 : 6).keys()].map((k) => before(view) + k);
  const cloudStart = before(views);
  return [...pose, ...[0, 1, 2].map((k) => cloudStart + 3 * point + k), lensAt, lensAt + 1, lensAt + 2];
};
const residual = (x, view, point) => {
  const { cameras, cloud, lens } = unpack(x);
  return project(lens, cameras[view], cloud[point]).map((v, k) => v - fixture.observations[view][point][k]);
};
const local = (x, view, point) => {
  let at = view === 0 ? 0 : 6 * (view - 1) - (view > 1 ? 1 : 0);
  const pose = view === 0 ? poses[0] : poses[view].map((value, k) => (view === 1 && k === 5 ? value : x[at++]));
  const start = 6 * (views - 1) - 1 + 3 * point;
  const value = project([assumedFocalPx * Math.exp(x[lensAt]), x[lensAt + 1], x[lensAt + 2]], pose, x.slice(start, start + 3));
  return value.map((v, k) => v - fixture.observations[view][point][k]);
};
const linearize = (x) => {
  const normalMatrix = Array.from({ length: count }, () => new Array(count).fill(0));
  const gradient = new Array(count).fill(0);
  let squares = 0;
  for (let view = 0; view < views; view++) {
    for (let point = 0; point < points; point++) {
      const value = local(x, view, point);
      squares += value[0] ** 2 + value[1] ** 2;
      const used = columns(view, point);
      const jacobian = used.map((column) => {
        const held = x[column];
        const step = 1e-6;
        x[column] = held + step;
        const up = local(x, view, point);
        x[column] = held - step;
        const down = local(x, view, point);
        x[column] = held;
        return up.map((v, k) => (v - down[k]) / (2 * step));
      });
      used.forEach((row, i) => {
        gradient[row] += jacobian[i][0] * value[0] + jacobian[i][1] * value[1];
        used.forEach((column, j) => (normalMatrix[row][column] += jacobian[i][0] * jacobian[j][0] + jacobian[i][1] * jacobian[j][1]));
      });
    }
  }
  return { normalMatrix, gradient, squares };
};
const priors = [priorSigma.logFocal, priorSigma.k1, priorSigma.k2];
const cost = (x) => {
  let total = priors.reduce((sum, sigma, k) => sum + (x[lensAt + k] / sigma) ** 2, 0);
  for (let view = 0; view < views; view++) for (let point = 0; point < points; point++) total += local(x, view, point).reduce((sum, v) => sum + v * v, 0);
  return total;
};

let x = [...poses.slice(1).flatMap((pose, view) => pose.filter((_, k) => !(view === 0 && k === 5))), ...world.flat(), 0, 0, 0];
let damping = 1e-3;
let current = cost(x);
for (let iteration = 0; iteration < 40; iteration++) {
  const { normalMatrix, gradient } = linearize(x);
  priors.forEach((sigma, k) => {
    normalMatrix[lensAt + k][lensAt + k] += 1 / sigma ** 2;
    gradient[lensAt + k] += x[lensAt + k] / sigma ** 2;
  });
  normalMatrix.forEach((row, i) => (row[i] *= 1 + damping));
  const step = math.flatten(math.lusolve(normalMatrix, gradient.map((v) => -v)));
  const moved = x.map((v, i) => v + step[i]);
  const next = cost(moved);
  if (next < current) {
    const gain = (current - next) / current;
    [x, current, damping] = [moved, next, damping / 10];
    if (gain < 1e-10) break;
  } else damping *= 10;
}
const { normalMatrix, squares } = linearize(x);
const variance = squares / (2 * views * points - count);
const information = normalMatrix.map((row) => row.map((v) => v / variance));
priors.forEach((sigma, k) => (information[lensAt + k][lensAt + k] += 1 / sigma ** 2));
const sigma = [0, 1, 2].map((k) => Math.sqrt(math.flatten(math.lusolve(information, information.map((_, i) => (i === lensAt + k ? 1 : 0))))[lensAt + k]));
const focal = assumedFocalPx * Math.exp(x[lensAt]);
const expected = { focalPx: +focal.toFixed(3), k1: +x[lensAt + 1].toFixed(5), k2: +x[lensAt + 2].toFixed(5), focalSigmaPx: +(focal * sigma[0]).toFixed(4), k1Sigma: +sigma[1].toFixed(6), k2Sigma: +sigma[2].toFixed(6), rmsPx: +Math.sqrt(squares / (views * points)).toFixed(4) };
console.log(JSON.stringify(expected));
if (write) writeFileSync(path, `${JSON.stringify({ ...fixture, expected }, null, 1).replace(/\[\s+(-?[\d.]+),\s+(-?[\d.]+)\s+\]/g, "[$1, $2]")}\n`);
