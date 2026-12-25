/**
 * 🔮️ three.js as the third-party oracle of the scene fixtures: curve lengths, areas, bounds, distances, regions and
 * rational splines. `node 🟦️.ts` regenerates `📏️measures.json`; `node 🟦️.ts --check` fails when it drifted.
 * @see https://threejs.org/docs/#api/en/extras/core/Curve
 */

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { CubicBezierCurve, EllipseCurve, LineCurve, Matrix3, ShapeUtils, Vector2, Vector4 } from "three";
import { NURBSCurve } from "three/examples/jsm/curves/NURBSCurve.js";

const fixtures = join(dirname(fileURLToPath(import.meta.url)), "..", "🧫️fixtures");
const section = JSON.parse(readFileSync(join(fixtures, "🔣️.json"), "utf8")).geometry;
const STEPS = 8192;
const byHandle = new Map(section.entities.map((entity) => [entity.handle, entity]));
const blocks = new Map(section.blocks.map((block) => [block.handle, block]));
const round = (value) => Math.round(value * 1e4) / 1e4 + 0;
const vector = ([x, y]) => new Vector2(x, y);

function bulge(a, b, value) {
  if (!value) return new LineCurve(vector(a), vector(b)).getPoints(1);
  const sweep = 4 * Math.atan(value);
  const offset = 0.5 / Math.tan(sweep / 2);
  const center = [(a[0] + b[0]) / 2 - (b[1] - a[1]) * offset, (a[1] + b[1]) / 2 + (b[0] - a[0]) * offset];
  const radius = Math.hypot(a[0] - center[0], a[1] - center[1]);
  const start = Math.atan2(a[1] - center[1], a[0] - center[0]);
  return new EllipseCurve(center[0], center[1], radius, radius, start, start + sweep, sweep < 0).getPoints(STEPS / 2);
}

function polyline(entity) {
  switch (entity.type) {
    case "line":
      return new LineCurve(vector(entity.from), vector(entity.to)).getPoints(1);
    case "circle":
      return new EllipseCurve(...entity.center, entity.radius, entity.radius, 0, 2 * Math.PI).getPoints(STEPS);
    case "arc":
      return new EllipseCurve(...entity.center, entity.radius, entity.radius, entity.start, entity.end).getPoints(STEPS);
    case "ellipse": {
      const [x, y] = entity.major;
      const major = Math.hypot(x, y);
      return new EllipseCurve(...entity.center, major, major * entity.ratio, 0, 2 * Math.PI, false, Math.atan2(y, x)).getPoints(STEPS);
    }
    case "lwpolyline": {
      const count = entity.closed ? entity.vertices.length : entity.vertices.length - 1;
      return Array.from({ length: count }, (_, i) => bulge(entity.vertices[i], entity.vertices[(i + 1) % entity.vertices.length], entity.bulges[i]).slice(i ? 1 : 0)).flat();
    }
    case "spline":
      return new NURBSCurve(entity.degree, entity.knots, entity.controls.map(([x, y]) => new Vector4(x, y, 0, 1))).getPoints(STEPS).map((point) => new Vector2(point.x, point.y));
    default:
      throw new Error(entity.type);
  }
}

function shapes(entity) {
  if (entity.type !== "insert") return [polyline(entity)];
  const block = blocks.get(entity.block);
  const [bx, by] = block.base ?? [0, 0];
  const [sx, sy] = entity.scale ?? [1, 1];
  const matrix = new Matrix3()
    .makeTranslation(...entity.at)
    .multiply(new Matrix3().makeRotation(entity.rotation ?? 0))
    .multiply(new Matrix3().makeScale(sx, sy))
    .multiply(new Matrix3().makeTranslation(-bx, -by));
  return block.entities.flatMap((handle) => shapes(byHandle.get(handle))).map((points) => points.map((point) => point.clone().applyMatrix3(matrix)));
}

function segmentDistance(point, a, b) {
  const along = b.clone().sub(a);
  const t = Math.min(1, Math.max(0, point.clone().sub(a).dot(along) / (along.lengthSq() || 1)));
  return point.distanceTo(a.clone().addScaledVector(along, t));
}

function segmentMeets(a, b, [x0, y0, x1, y1]) {
  let low = 0;
  let high = 1;
  for (const [origin, delta, min, max] of [[a.x, b.x - a.x, x0, x1], [a.y, b.y - a.y, y0, y1]]) {
    if (delta === 0) {
      if (origin < min || origin > max) return false;
      continue;
    }
    const [near, far] = [(min - origin) / delta, (max - origin) / delta].sort((p, q) => p - q);
    low = Math.max(low, near);
    high = Math.min(high, far);
  }
  return low <= high;
}

const drawn = new Map(blocks.get(section.modelSpace).entities.map((handle) => [handle, shapes(byHandle.get(handle))]));
const segments = (parts) => parts.flatMap((points) => points.slice(1).map((point, i) => [points[i], point]));
const box = (parts) => {
  const xs = parts.flat().map((point) => point.x);
  const ys = parts.flat().map((point) => point.y);
  return [xs.reduce((a, b) => Math.min(a, b)), ys.reduce((a, b) => Math.min(a, b)), xs.reduce((a, b) => Math.max(a, b)), ys.reduce((a, b) => Math.max(a, b))];
};

const entities = [...drawn].map(([handle, parts]) => {
  const entity = byHandle.get(handle);
  const closed = entity.type === "circle" || entity.type === "ellipse" || entity.closed === true;
  return {
    handle,
    length: round(segments(parts).reduce((sum, [a, b]) => sum + a.distanceTo(b), 0)),
    area: closed ? round(Math.abs(ShapeUtils.area(parts[0]))) : null,
    bounds: box(parts).map(round),
  };
});

const nearest = [];
for (let x = 0; x < 120; x++) {
  for (let y = 0; y < 24; y++) {
    const probe = new Vector2(x * 0.93 - 2, y * 0.93 - 4);
    const near = [...drawn].map(([handle, parts]) => [segments(parts).reduce((best, [a, b]) => Math.min(best, segmentDistance(probe, a, b)), Infinity), handle]).sort((p, q) => p[0] - q[0]);
    if (Math.abs(near[0][0] - 0.3) > 0.01 && near[1][0] - near[0][0] > 0.01 && near[0][0] < 0.3) nearest.push({ point: [round(probe.x), round(probe.y)], handle: near[0][1] });
  }
}

const regions = [];
for (let x = 0; x < 8; x++) {
  for (let y = 0; y < 3; y++) {
    const rect = [x * 13 - 6.3, y * 6 - 5.1, x * 13 + 11.9, y * 6 + 7.7].map(round);
    const inside = (parts) => {
      const [x0, y0, x1, y1] = box(parts);
      return x0 >= rect[0] && y0 >= rect[1] && x1 <= rect[2] && y1 <= rect[3];
    };
    regions.push({
      rect,
      window: [...drawn].filter(([, parts]) => inside(parts)).map(([handle]) => handle),
      crossing: [...drawn].filter(([, parts]) => segments(parts).some(([a, b]) => segmentMeets(a, b, rect))).map(([handle]) => handle),
    });
  }
}

const rational = { degree: 2, knots: [0, 0, 0, 1, 2, 2, 2], controls: [[0, 0], [1, 2], [3, -1], [4, 0]], weights: [1, 0.5, 2, 1] };
const curve = new NURBSCurve(rational.degree, rational.knots, rational.controls.map(([x, y], i) => new Vector4(x, y, 0, rational.weights[i])));
const samples = Array.from({ length: 101 }, (_, i) => curve.getPoint(i / 100)).map((point) => [Math.round(point.x * 1e7) / 1e7, Math.round(point.y * 1e7) / 1e7]);
const bezier = new CubicBezierCurve(vector([0, 0]), vector([1, 2]), vector([3, 2]), vector([4, 0]));
bezier.arcLengthDivisions = STEPS;

const measures = `${JSON.stringify({ entities, nearest, regions, rational: { ...rational, samples }, bezier: { points: [[0, 0], [1, 2], [3, 2], [4, 0]], length: round(bezier.getLength()) } })}\n`;
const target = join(fixtures, "📏️measures.json");
if (process.argv.includes("--check")) {
  if (readFileSync(target, "utf8") !== measures) throw new Error("📏️measures.json differs from the three.js oracle");
} else {
  writeFileSync(target, measures);
}
