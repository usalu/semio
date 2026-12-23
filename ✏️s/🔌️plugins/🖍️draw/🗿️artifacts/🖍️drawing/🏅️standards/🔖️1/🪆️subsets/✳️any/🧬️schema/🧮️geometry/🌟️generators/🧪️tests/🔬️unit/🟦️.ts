/** 🌟️ Tool generators against the neutral fixtures, with outlines Three.js builds from the parameters as the independent oracle. */
import { expect, test } from "bun:test";
import polygonClipping from "polygon-clipping";
import { CubicBezierCurve, EllipseCurve, Line3, Shape, Vector2, Vector3 } from "three";
import type { PathSegment } from "@semio-tech/framework/2d";
import { constrainDrag, generatorSegments } from "../../🟦️.ts";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🌟️generators/🔣️.json";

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

const close = (actual: unknown, expected: unknown): void => {
  if (typeof expected === "number") expect(actual as number).toBeCloseTo(expected, 7);
  else if (expected !== null && typeof expected === "object") {
    expect(Object.keys(actual as object).sort()).toEqual(Object.keys(expected).sort());
    for (const [key, value] of Object.entries(expected)) close((actual as Record<string, unknown>)[key], value);
  } else expect(actual).toEqual(expected);
};

for (const sample of cases.drags) test(`drag constraint: ${sample.name}`, () => {
  close(constrainDrag(sample.utility, sample.start as Point, sample.end as Point, sample.constrained, sample.centered), sample.expected);
});

for (const sample of cases.shapes) test(`generated outline: ${sample.name}`, () => {
  close(generatorSegments(sample.utility, sample.start as Point, sample.end as Point, sample.options), sample.expected);
});

const shape = (name: string) => cases.shapes.find(sample => sample.name === name)!;
const outline = (name: string) => outlines(generatorSegments(shape(name).utility, shape(name).start as Point, shape(name).end as Point, shape(name).options)!)[0]!;
const apart = (a: Vector2[], b: Vector2[]) => Math.max(deviation(a, b), deviation(b, a));

/** 🟦️ The area covered by exactly one of two outlines. */
function difference(a: Vector2[], b: Vector2[]): number {
  const ring = (points: Vector2[]) => [points.map(point => [point.x, point.y] as [number, number])];
  return polygonClipping.xor(ring(a), ring(b)).reduce((total, polygon) => total + polygon.reduce((sum, loop, hole) => {
    const area = Math.abs(loop.reduce((twice, [x, y], index) => twice + x * loop[(index + 1) % loop.length]![1] - loop[(index + 1) % loop.length]![0] * y, 0)) / 2;
    return sum + (hole === 0 ? area : -area);
  }, 0), 0);
}

/** 🔵️ `count` evenly stepped corners of an ellipse from `start` radians, closed, as Three.js places them. */
const corners = (x: number, y: number, rx: number, ry: number, count: number, start = -Math.PI / 2) => new EllipseCurve(x, y, rx, ry, start, start + Math.PI * 2).getPoints(count);

test("rounded rectangle matches the Three.js shape of four tangent arcs", () => {
  const oracle = new Shape();
  oracle.moveTo(12, 0);
  oracle.lineTo(88, 0);
  oracle.absarc(88, 12, 12, -Math.PI / 2, 0, false);
  oracle.lineTo(100, 48);
  oracle.absarc(88, 48, 12, 0, Math.PI / 2, false);
  oracle.lineTo(12, 60);
  oracle.absarc(12, 48, 12, Math.PI / 2, Math.PI, false);
  oracle.lineTo(0, 12);
  oracle.absarc(12, 12, 12, Math.PI, Math.PI * 1.5, false);
  const points = oracle.getPoints(96);
  expect(apart(outline("rounded-rect"), points)).toBeLessThan(0.01);
  expect(difference(outline("rounded-rect"), points)).toBeLessThan(1);
});

test("regular polygons and stars match the corners Three.js places on the ellipse", () => {
  for (const [name, x, y, rx, ry, sides] of [["hexagon", 50, 50, 50, 50, 6], ["triangle-stretched", 100, 50, 100, 50, 3]] as const) {
    const oracle = corners(x, y, rx, ry, sides);
    expect(apart(outline(name), oracle)).toBeLessThan(1e-6);
    expect(difference(outline(name), oracle)).toBeLessThan(1e-6);
  }
  for (const [name, center, inner, tips] of [["star-five", 50, 25, 5], ["star-eight-thin", 0, 10, 8]] as const) {
    const outer = corners(center, center, 50, 50, tips), valleys = corners(center, center, inner, inner, tips, -Math.PI / 2 + Math.PI / tips);
    const oracle = outer.slice(0, tips).flatMap((tip, index) => [tip, valleys[index]!]);
    oracle.push(oracle[0]!);
    expect(apart(outline(name), oracle)).toBeLessThan(1e-6);
    expect(difference(outline(name), oracle)).toBeLessThan(1e-6);
  }
});

test("arcs lie on the Three.js ellipse arc and span the requested sweep", () => {
  for (const [name, width, height, sweep] of [["arc-three-quarter", 100, 100, 270], ["arc-full-ellipse", 120, 80, 360], ["arc-small", 100, 100, 30]] as const) {
    const oracle = new EllipseCurve(width / 2, height / 2, width / 2, height / 2, -Math.PI / 2, -Math.PI / 2 + sweep * Math.PI / 180).getPoints(720);
    expect(apart(outline(name), oracle)).toBeLessThan(0.05);
  }
});

test("spirals follow the Archimedean radius within a fraction of a unit", () => {
  const oracle = Array.from({ length: 2001 }, (_, index) => new Vector2(100 * index / 2000, 0).rotateAround(new Vector2(), -Math.PI / 2 + Math.PI * 6 * index / 2000).add(new Vector2(100, 100)));
  expect(apart(outline("spiral-three"), oracle)).toBeLessThan(0.25);
});
