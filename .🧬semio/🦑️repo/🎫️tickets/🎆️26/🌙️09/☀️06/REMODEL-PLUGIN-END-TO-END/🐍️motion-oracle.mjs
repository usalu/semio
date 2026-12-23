/** 🔮️ Third-party (mathjs) oracle of the motion fixture: static-hypothesis DLT reprojection RMS and windowed-DLT mean speed from exact projections. Pass --write to store the expectation. */
import { readFileSync, writeFileSync } from "node:fs";
import { create, all } from "mathjs";

const math = create(all);
const path = process.argv[2];
const fixture = JSON.parse(readFileSync(path, "utf8"));
const { fx, fy, cx, cy } = fixture.intrinsics;
const dt = fixture.frameIntervalMs / 1000;
const camera = (i) => fixture.cameraStep.map((s) => s * i);
const project = (p, c) => {
  const [x, y, z] = p.map((v, k) => v - c[k]);
  return [(fx * x) / z + cx, (fy * y) / z + cy];
};
const triangulate = (frames, pixels) => {
  const rows = frames.flatMap((i, n) => {
    const c = camera(i);
    const ray = [(pixels[n][0] - cx) / fx, (pixels[n][1] - cy) / fy];
    const p = [[1, 0, 0, -c[0]], [0, 1, 0, -c[1]], [0, 0, 1, -c[2]]];
    return [0, 1].map((a) => p[2].map((v, k) => ray[a] * v - p[a][k]));
  });
  const { eigenvectors } = math.eigs(math.multiply(math.transpose(rows), rows));
  const smallest = eigenvectors.reduce((a, b) => (Math.abs(a.value) <= Math.abs(b.value) ? a : b));
  const v = math.flatten(smallest.vector.valueOf ? smallest.vector.valueOf() : smallest.vector);
  return [v[0] / v[3], v[1] / v[3], v[2] / v[3]];
};
const results = fixture.points.map(({ start, velocity }) => {
  const frames = [...Array(fixture.frames).keys()];
  const pixels = frames.map((i) => project(start.map((s, k) => s + velocity[k] * dt * i), camera(i)));
  const point = triangulate(frames, pixels);
  const rms = Math.sqrt(math.mean(frames.map((i) => project(point, camera(i)).reduce((sum, v, k) => sum + (v - pixels[i][k]) ** 2, 0))));
  if (rms <= fixture.config.staticThresholdPx) return { moving: false, rms, speed: 0 };
  const path = pixels.map((pixel) => pixel.map((v) => Number(v.toFixed(3))));
  const trajectory = frames.map((i) => {
    const window = frames.slice(Math.max(0, i - 3), i + 4);
    return triangulate(window, window.map((j) => pixels[j]));
  });
  const length = trajectory.slice(1).reduce((sum, p, i) => sum + math.distance(p, trajectory[i]), 0);
  return { moving: true, rms, path, speed: length / (dt * (fixture.frames - 1)) };
});
const moving = results.filter((r) => r.moving);
const actual = { tracks: results.length, moving: moving.length, length: fixture.frames, meanSpeed: Number(moving[0].speed.toFixed(6)), staticRmsPx: Number(moving[0].rms.toFixed(6)), movingPath: moving[0].path };
console.log(JSON.stringify(results), "\n", JSON.stringify(actual));
if (process.argv[3] === "--write") writeFileSync(path, readFileSync(path, "utf8").replace(/"expected": \{.*\}/, `"expected": ${JSON.stringify(actual).replaceAll(",", ", ").replaceAll(":", ": ").replace("{", "{ ").replace("}", " }")}`));
