/** 🧽️ Erasing against the neutral trails; Three.js evaluates the surviving curves and the authored one independently. */
import { expect, test } from "bun:test";
import { CubicBezierCurve, Line3, Vector2, Vector3 } from "three";
import type { PathSegment } from "@semio-tech/framework/2d";
import { eraseContours } from "../../🟦️.ts";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🧽️eraser/🔣️.json";

type Point = [number, number];

const numbers = (segments: PathSegment[]) => segments.flatMap(segment => segment.kind === "cubic" ? [...segment.ctrl1, ...segment.ctrl2, ...segment.to] : segment.kind === "close" ? [] : segment.to);

for (const sample of cases) test(`eraser: ${sample.name}`, () => {
  const erased = eraseContours(sample.segments as PathSegment[], sample.trail as Point[], sample.radius);
  if (sample.expected === null) return expect(erased).toBeNull();
  expect(erased!.map(segment => segment.kind)).toEqual(sample.expected.map(segment => segment.kind as PathSegment["kind"]));
  const expected = numbers(sample.expected as PathSegment[]);
  numbers(erased!).forEach((value, index) => expect(value).toBeCloseTo(expected[index]!, 6));
});

test("a curve keeps exactly the parts Three.js finds outside the band", () => {
  const authored = new CubicBezierCurve(new Vector2(0, 0), new Vector2(30, 80), new Vector2(70, -80), new Vector2(100, 0));
  const trail: Point[] = [[20, -60], [50, 0], [80, 60]], radius = 9;
  const erased = eraseContours([{ kind: "move", to: [0, 0] }, { kind: "cubic", ctrl1: [30, 80], ctrl2: [70, -80], to: [100, 0] }], trail, radius)!;
  const reference = authored.getPoints(4000);
  const distance = (point: Vector2) => Math.min(...trail.slice(1).map((to, index) => new Line3(new Vector3(...trail[index]!, 0), new Vector3(...to, 0)).closestPointToPoint(new Vector3(point.x, point.y, 0), true, new Vector3()).distanceTo(new Vector3(point.x, point.y, 0))));
  let at = new Vector2();
  const survivors: Vector2[] = [];
  for (const segment of erased) {
    if (segment.kind === "cubic") survivors.push(...new CubicBezierCurve(at, new Vector2(...segment.ctrl1), new Vector2(...segment.ctrl2), new Vector2(...segment.to)).getPoints(400));
    if (segment.kind !== "close") at = new Vector2(...segment.to);
  }
  for (const point of survivors) {
    expect(distance(point)).toBeGreaterThan(radius - 0.05);
    expect(Math.min(...reference.map(other => other.distanceTo(point)))).toBeLessThan(0.1);
  }
  for (const point of reference.filter(point => distance(point) > radius + 0.05)) expect(Math.min(...survivors.map(other => other.distanceTo(point)))).toBeLessThan(0.6);
});
