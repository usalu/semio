/** 〰️ Stroke fitting against the neutral strokes; Three.js measures the deviation of every sample from the fitted path. */
import { expect, test } from "bun:test";
import { CubicBezierCurve, Line3, Path, Vector2, Vector3 } from "three";
import type { PathSegment } from "@semio-tech/framework/2d";
import { fitRings, fitStroke, simplifyPath, StrokeFitter, STROKE_CURVE_CAPACITY, STROKE_WINDOW } from "../../🟦️.ts";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/〰️fitting/🔣️.json";
import contourCases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/〰️fitting/⭕️rings/🔣️.json";

type Point = [number, number];

/** 🧭️ The subpaths as Three.js evaluates them: every cubic through `CubicBezierCurve`, straight and closing edges as they stand. */
function outlines(segments: PathSegment[]): Vector2[][] {
  const paths: Vector2[][] = [];
  for (const segment of segments) {
    const points = paths.at(-1);
    if (segment.kind === "move") paths.push([new Vector2(...segment.to)]);
    else if (segment.kind === "line") points!.push(new Vector2(...segment.to));
    else if (segment.kind === "cubic") points!.push(...new CubicBezierCurve(points!.at(-1)!.clone(), new Vector2(...segment.ctrl1), new Vector2(...segment.ctrl2), new Vector2(...segment.to)).getPoints(96).slice(1));
    else if (segment.kind === "close") points!.push(points![0]!.clone());
  }
  return paths;
}

/** 📏️ The farthest any of `points` lies from the nearest edge of the polylines `to`. */
function deviation(points: Vector2[], ...to: Vector2[][]): number {
  const edge = new Line3(), probe = new Vector3(), nearest = new Vector3();
  let worst = 0;
  for (const point of points) {
    let best = Number.POSITIVE_INFINITY;
    probe.set(point.x, point.y, 0);
    for (const polyline of to) for (let index = 1; index < polyline.length; index++) {
      edge.start.set(polyline[index - 1]!.x, polyline[index - 1]!.y, 0);
      edge.end.set(polyline[index]!.x, polyline[index]!.y, 0);
      best = Math.min(best, (edge.start.equals(edge.end) ? edge.start : edge.closestPointToPoint(probe, true, nearest)).distanceToSquared(probe));
    }
    worst = Math.max(worst, best);
  }
  return Math.sqrt(worst);
}

const vectors = (samples: Point[]) => samples.map(sample => new Vector2(...sample));

const points = (segments: PathSegment[]) => segments.flatMap(segment => segment.kind === "move" ? segment.to : segment.kind === "cubic" ? [...segment.ctrl1, ...segment.ctrl2, ...segment.to] : []);

for (const sample of cases) test(`stroke: ${sample.name}`, () => {
  const fitted = fitStroke(sample.samples as Point[], sample.tolerance, sample.closeRadius);
  if (sample.expected === null) return expect(fitted).toBeNull();
  expect(fitted!.map(segment => segment.kind)).toEqual(sample.expected.map(segment => segment.kind as PathSegment["kind"]));
  const expected = points(sample.expected as PathSegment[]);
  points(fitted!).forEach((value, index) => expect(value).toBeCloseTo(expected[index]!, 6));
  expect(deviation(vectors(sample.samples as Point[]), ...outlines(fitted!))).toBeLessThanOrEqual(sample.tolerance);
});

const stroke = (name: string) => cases.find(sample => sample.name === name)!;

test("a sharp corner stays a corner and a released loop closes", () => {
  const corner = fitStroke(stroke("right-angle").samples as Point[], 2, 8)!;
  expect(corner.length).toBe(3);
  expect((corner[1] as { to: Point }).to).toEqual([80, 0]);
  expect(fitStroke(stroke("circle-closed").samples as Point[], 1, 8)!.at(-1)!.kind).toBe("close");
  expect(fitStroke(stroke("straight").samples as Point[], 2, 8)!.at(-1)!.kind).toBe("cubic");
});

test("a long stroke keeps a bounded window and freezes its head", () => {
  const fitter = new StrokeFitter(2);
  for (const sample of stroke("long-wave").samples as Point[]) {
    fitter.push(sample);
    expect(fitter.pending.length).toBeLessThan(STROKE_WINDOW);
  }
  expect(fitter.curves.length).toBeGreaterThan(0);
  const before = fitter.curves.length;
  expect(fitter.finish(8)!.length).toBeGreaterThan(before);
  expect(fitter.curves.length).toBe(before);
});

test("a stroke beyond the curve capacity keeps every sample at a doubled tolerance", () => {
  const samples = Array.from({ length: 2600 }, (_, index): Point => [index * 40, (index % 2) * 30]);
  const fitted = fitStroke(samples, 1, 0)!;
  expect(fitted.length - 1).toBeGreaterThan(STROKE_CURVE_CAPACITY * 2);
  expect((fitted.at(-1) as { to: Point }).to).toEqual(samples.at(-1)!);
  expect(deviation(vectors(samples.filter((_, index) => index % 97 === 0)), ...outlines(fitted))).toBeLessThanOrEqual(4);
});

test("closing trims the overshoot only within tolerance", () => {
  for (const drift of [0, 40]) {
    const samples = Array.from({ length: 161 }, (_, index): Point => {
      const angle = index * 0.04, radius = 50 + Math.max(0, angle - 2 * Math.PI) * drift;
      return [radius * Math.cos(angle), radius * Math.sin(angle)];
    });
    const fitted = fitStroke(samples, 1, 8)!;
    expect(fitted.at(-1)!.kind).toBe("close");
    expect(deviation(vectors(samples), ...outlines(fitted))).toBeLessThanOrEqual(1);
  }
});

test("the release sample is reached exactly", () => {
  const fitter = new StrokeFitter(4);
  for (let index = 0; index <= 20; index++) fitter.push([index * 5, 0]);
  fitter.end([100.5, 0.25]);
  expect((fitter.finish(0)!.at(-1) as { to: Point }).to).toEqual([100.5, 0.25]);
});

test("random smooth strokes stay within tolerance", () => {
  let seed = 7;
  const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  for (let run = 0; run < 40; run++) {
    const tolerance = 0.5 + random() * 4;
    let [x, y, heading] = [0, 0, 0];
    const samples = Array.from({ length: 50 + Math.floor(random() * 500) }, (): Point => {
      heading += (random() - 0.5) * 0.6;
      const step = 0.5 + random() * 8;
      return [x += Math.cos(heading) * step, y += Math.sin(heading) * step];
    });
    expect(deviation(vectors(samples), ...outlines(fitStroke(samples, tolerance, 0)!))).toBeLessThanOrEqual(tolerance);
  }
});

for (const row of contourCases) test(`contour: ${row.name} stays within tolerance in both directions`, () => {
  const rings = row.rings as Point[][], fitted = fitRings(rings, row.tolerance);
  expect(fitted.length).toBeLessThanOrEqual(row.maximumSegments);
  if (row.kinds) expect(fitted.map(segment => segment.kind)).toEqual(row.kinds as PathSegment["kind"][]);
  if (!fitted.length) return;
  const compound = outlines(fitted);
  const source = rings.map(ring => [...ring, ring[0]!].map(point => new Vector2(...point)));
  const spaced = (polyline: Vector2[]) => {
    const path = new Path();
    path.moveTo(polyline[0]!.x, polyline[0]!.y);
    for (const point of polyline.slice(1)) path.lineTo(point.x, point.y);
    return path.getSpacedPoints(512);
  };
  const worst = (from: Vector2[][], to: Vector2[][]) => Math.max(...from.map(polyline => deviation(spaced(polyline), ...to)));
  expect(worst(source, compound)).toBeLessThanOrEqual(row.tolerance * 1.5);
  expect(worst(compound, source)).toBeLessThanOrEqual(row.tolerance * 1.5);
});

test("contour: flattening plus fitting stays within a tenth of the true circle", () => {
  const radius = 50, count = Math.ceil(Math.PI / Math.acos(1 - 0.02 / radius));
  const ring = Array.from({ length: count }, (_, at): Point => [radius * Math.cos(2 * Math.PI * at / count), radius * Math.sin(2 * Math.PI * at / count)]);
  const [outline] = outlines(fitRings([ring], 0.05));
  const path = new Path();
  path.moveTo(outline![0]!.x, outline![0]!.y);
  for (const point of outline!.slice(1)) path.lineTo(point.x, point.y);
  for (const point of path.getSpacedPoints(1024)) expect(Math.abs(point.length() - radius)).toBeLessThanOrEqual(0.1);
});

test("simplify: fewer segments within tolerance of the Three.js original, corners kept", () => {
  const radius = 60, count = 90, tolerance = 0.5;
  const arc = Array.from({ length: count }, (_, index): PathSegment => ({ kind: "line", to: [radius * Math.cos(Math.PI * (index + 1) / count), radius * Math.sin(Math.PI * (index + 1) / count)] }));
  const authored: PathSegment[] = [{ kind: "move", to: [radius, 0] }, ...arc, { kind: "line", to: [-radius, -40] }, { kind: "line", to: [radius, -40] }, { kind: "close" }];
  const simplified = simplifyPath(authored, tolerance);
  expect(simplified.length).toBeLessThan(12);
  expect(simplified.at(-1)!.kind).toBe("close");
  const [before] = outlines(authored), [after] = outlines(simplified);
  const spaced = (polyline: Vector2[]) => {
    const path = new Path();
    path.moveTo(polyline[0]!.x, polyline[0]!.y);
    for (const point of polyline.slice(1)) path.lineTo(point.x, point.y);
    return path.getSpacedPoints(1024);
  };
  expect(deviation(spaced(before!), after!)).toBeLessThanOrEqual(tolerance * 1.5);
  expect(deviation(spaced(after!), before!)).toBeLessThanOrEqual(tolerance * 1.5);
  const anchored = (segments: readonly PathSegment[], corner: number[]) => segments.some(segment => segment.kind !== "close" && Math.hypot(segment.to[0] - corner[0]!, segment.to[1] - corner[1]!) < 1e-6);
  for (const corner of [[-radius, -40], [radius, -40]]) expect(anchored(simplified, corner)).toBe(true);
  const sharp: PathSegment[] = [{ kind: "move", to: [radius, 0] }, ...arc, { kind: "line", to: [-radius - 40, 0] }, { kind: "line", to: [-radius - 80, 0] }];
  expect(anchored(simplifyPath(sharp, tolerance), [-radius, 0])).toBe(true);
});
