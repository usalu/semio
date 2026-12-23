/** ➰️ Third-party oracle of the spline contact fixture: three evaluates every curve, closed-form roots give the hits. */
import { expect, test } from "bun:test";
import { QuadraticBezierCurve3, Vector3 } from "three";
import fixture from "./🧫️fixtures/🔣️spline-contacts.json";

type Curve = { quadratic?: number[][]; vertex?: number[]; sign?: number; line?: number[][]; circle?: number };

const vector = (xyz: number[]) => new Vector3().fromArray(xyz);

function onCurve(curve: Curve, point: Vector3): number {
  if (curve.circle !== undefined) return Math.abs(Math.hypot(point.x, point.y) - curve.circle) + Math.abs(point.z);
  if (curve.line) {
    const direction = vector(curve.line[1]).sub(vector(curve.line[0])).normalize();
    return point.clone().sub(vector(curve.line[0])).cross(direction).length();
  }
  const [x, y] = curve.vertex!;
  return Math.abs(point.y - (curve.sign! * (point.x - x) ** 2 + y)) + Math.abs(point.z);
}

test("three traces each quadratic fixture curve on its implicit equation", () => {
  for (const row of fixture.cases)
    for (const curve of [row.a, row.b] as Curve[]) {
      if (!curve.quadratic) continue;
      const [from, control, to] = curve.quadratic.map(vector);
      for (const point of new QuadraticBezierCurve3(from, control, to).getPoints(32)) expect(onCurve(curve, point)).toBeLessThan(1e-12);
    }
});

function roots(a: Curve, b: Curve): number[][] {
  if (b.circle !== undefined) {
    const height = a.vertex![1];
    const half = Math.sqrt(b.circle ** 2 - height ** 2);
    return [[-half, height, 0], [half, height, 0]];
  }
  const [x, y] = a.vertex!;
  const other = b.vertex?.[1] ?? 0;
  const curvature = a.sign! - (b.sign ?? 0);
  const square = (other - y) / curvature;
  if (square < 0) return [];
  const half = Math.sqrt(square);
  return (half === 0 ? [x] : [x - half, x + half]).map((at) => [at, a.sign! * (at - x) ** 2 + y, 0]);
}

test("closed-form roots equal the pinned hits and lie on both curves", () => {
  for (const row of fixture.cases) {
    if (!row.hits?.length) continue;
    const expected = roots(row.a as Curve, row.b as Curve);
    expect(expected.length).toBe(row.hits!.length);
    row.hits!.forEach((hit, index) => {
      const point = vector(hit.point);
      expect(point.distanceTo(vector(expected[index]))).toBeLessThan(fixture.pointTolerance);
      expect(onCurve(row.a as Curve, point)).toBeLessThan(1e-12);
      expect(onCurve(row.b as Curve, point)).toBeLessThan(1e-12);
      if ("parameterB" in hit) expect(Math.abs(Math.atan2(point.y, point.x) - (hit.parameterB as number))).toBeLessThan(1e-12);
    });
  }
});

test("three places every overlap interval on both curves", () => {
  for (const row of fixture.cases) {
    if ("incomplete" in row) expect(row.a).toEqual(row.b);
    if (!("overlaps" in row)) continue;
    const [a, b] = [row.a, row.b].map((curve) => {
      const [from, control, to] = (curve as Curve).quadratic!.map(vector);
      return new QuadraticBezierCurve3(from, control, to);
    });
    for (const overlap of row.overlaps!)
      for (let step = 0; step <= 16; step++) {
        const at = ([from, to]: number[]) => from + ((to - from) * step) / 16;
        expect(a.getPoint(at(overlap.a)).distanceTo(b.getPoint(at(overlap.b)))).toBeLessThan(1e-12);
      }
  }
});
