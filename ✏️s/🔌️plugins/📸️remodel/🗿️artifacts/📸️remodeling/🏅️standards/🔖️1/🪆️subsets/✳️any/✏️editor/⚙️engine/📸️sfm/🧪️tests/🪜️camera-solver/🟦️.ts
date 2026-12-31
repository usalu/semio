/** 🪜️ The camera-solver fixture against mathjs: the parallax and planarity that rank seed pairs, the similarity that joins two models (Horn's quaternion method) and the visibility that orders a late frame. */
import { expect, test } from "bun:test";
import { eigs, lusolve, matrix, multiply, transpose } from "mathjs";
import fixture from "../🧫️fixtures/🪜️camera-solver.json";

type V = number[];
const { lens, ranking, late, merge } = fixture;
const ray = (pixel: V): V => [(pixel[0] - lens.principalPoint[0]) / lens.focal, (pixel[1] - lens.principalPoint[1]) / lens.focal, 1];
const unit = (v: V): V => v.map((x) => x / Math.hypot(...v));
const dot = (a: V, b: V) => a.reduce((sum, x, i) => sum + x * b[i], 0);
const rodrigues = (w: V): number[][] => {
  const angle = Math.hypot(...w);
  if (angle < 1e-12) return [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
  const [x, y, z] = w.map((value) => value / angle);
  const c = Math.cos(angle);
  const s = Math.sin(angle);
  return [
    [c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s],
    [y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s],
    [z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)],
  ];
};
const median = (values: number[]) => values.slice().sort((a, b) => a - b)[Math.floor(values.length / 2)];

/** Median ray angle in degrees once the relative rotation is removed. */
const parallax = (views: number[][][], pair: number[], matches: number) => {
  const [a, b] = pair.map((view) => rodrigues(ranking.cameras[view].rotation));
  const relative = multiply(b, transpose(a)) as number[][];
  return median(views[pair[0]].slice(0, matches).map((pixel, i) => (Math.acos(Math.min(1, dot(unit(multiply(relative, ray(pixel)) as number[]), unit(ray(views[pair[1]][i]))))) * 180) / Math.PI));
};

/** Share of the matches the least-squares homography (h33 = 1) explains within two pixels. */
const homographyShare = (views: number[][][], pair: number[]) => {
  const pairs = views[pair[0]].map((pixel, i) => [ray(pixel), ray(views[pair[1]][i])]);
  const rows = pairs.flatMap(([[x, y], [u, v]]) => [[x, y, 1, 0, 0, 0, -u * x, -u * y], [0, 0, 0, x, y, 1, -v * x, -v * y]]);
  const right = pairs.flatMap(([, [u, v]]) => [u, v]);
  const h = (lusolve(matrix(multiply(transpose(rows), rows) as number[][]), multiply(transpose(rows), right) as number[]).valueOf() as number[][]).map((row) => row[0]);
  return pairs.filter(([[x, y], [u, v]]) => {
    const w = h[6] * x + h[7] * y + 1;
    return Math.hypot((h[0] * x + h[1] * y + h[2]) / w - u, (h[3] * x + h[4] * y + h[5]) / w - v) <= 2 / lens.focal;
  }).length / pairs.length;
};

test("the wider pair outweighs the narrow one with twice the matches", () => {
  const weight = (entry: { pair: number[]; matches: number }) => entry.matches * Math.min(1, parallax(ranking.volume, entry.pair, entry.matches) / 10);
  expect(parallax(ranking.volume, ranking.narrow.pair, ranking.narrow.matches)).toBeLessThan(2);
  expect(parallax(ranking.volume, ranking.wide.pair, ranking.wide.matches)).toBeGreaterThan(8);
  expect(weight(ranking.wide)).toBeGreaterThan(weight(ranking.narrow));
});

test("one homography explains the plane and not the volume", () => {
  expect(parallax(ranking.volume, ranking.planar.pair, ranking.planar.matches)).toBeLessThan(10);
  expect(homographyShare(ranking.plane, ranking.planar.pair)).toBeGreaterThan(0.95);
  expect(homographyShare(ranking.volume, ranking.planar.pair)).toBeLessThan(0.7);
});

test("the expected similarity is Horn's least-squares solution over the agreeing points", () => {
  const source = merge.inliers.map((i) => merge.source[i]);
  const target = merge.inliers.map((i) => merge.target[i]);
  const centre = (points: V[]) => [0, 1, 2].map((axis) => points.reduce((sum, p) => sum + p[axis], 0) / points.length);
  const [cs, ct] = [centre(source), centre(target)];
  const s = source.map((p) => p.map((x, i) => x - cs[i]));
  const t = target.map((p) => p.map((x, i) => x - ct[i]));
  const m = multiply(transpose(s), t) as number[][];
  const [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = m;
  const n = [
    [xx + yy + zz, yz - zy, zx - xz, xy - yx],
    [yz - zy, xx - yy - zz, xy + yx, zx + xz],
    [zx - xz, xy + yx, -xx + yy - zz, yz + zy],
    [xy - yx, zx + xz, yz + zy, -xx - yy + zz],
  ];
  const largest = eigs(n).eigenvectors.reduce((best, next) => ((next.value as number) > (best.value as number) ? next : best));
  const [w, x, y, z] = unit((largest.vector as number[]).valueOf() as number[]);
  const rotation = [
    [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
    [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
    [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
  ];
  const turned = s.map((p) => multiply(rotation, p) as number[]);
  const scale = turned.reduce((sum, p, i) => sum + dot(p, t[i]), 0) / s.reduce((sum, p) => sum + dot(p, p), 0);
  const translation = ct.map((value, i) => value - scale * (multiply(rotation, cs) as number[])[i]);
  expect(scale).toBeCloseTo(merge.expected.scale, 9);
  rotation.flat().forEach((value, i) => expect(value).toBeCloseTo(merge.expected.matrix.flat()[i], 9));
  translation.forEach((value, i) => expect(value).toBeCloseTo(merge.expected.translation[i], 9));
  expect(Math.abs(scale - merge.similarity.scale)).toBeLessThan(0.01);
});

test("the late frame sees more points than its neighbour before it can be placed, and enough good ones after", () => {
  const tracks = (frame: number) => new Map(late.observations[frame].map(([track, u, v]) => [track, [u, v]]));
  const registered = [tracks(0), tracks(1)];
  const before = (frame: number) => [...tracks(frame).keys()].filter((track) => registered.every((view) => view.has(track)));
  const after = (frame: number) => [...tracks(frame).keys()].filter((track) => [...registered, tracks(late.after)].filter((view) => view.has(track)).length >= 2);
  const spread = (frame: number) => [2, 4, 8].reduce((sum, grid) => sum + grid * grid * new Set(before(frame).map((track) => tracks(frame).get(track)!.map((value, axis) => Math.min(grid - 1, Math.floor((value / lens.size[axis]) * grid))).join())).size, 0);
  expect(spread(late.frame)).toBeGreaterThan(spread(late.after));
  expect(after(late.frame).length).toBeGreaterThanOrEqual(Math.ceil(before(late.frame).length * 1.25));
});
