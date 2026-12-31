import { expect, test } from "bun:test";
import { Vector3 } from "three";
import { generateStereographicPatch } from "./triple-stereographic.ts";
import type { SphereCutVector } from "./🟦️.ts";
import fixture from "./triple-stereographic-cases.json";

const seam = (angle: number): SphereCutVector[] => Array.from({ length: fixture.segments + 1 }, (_, i) => {
  const t = Math.PI * i / fixture.segments;
  return [Math.fround(Math.sin(t) * Math.cos(angle)), Math.fround(Math.sin(t) * Math.sin(angle)), Math.fround(-Math.cos(t))];
});
const first = seam(0), second = seam(fixture.wedgeAngle);
second[0] = first[0]!; second[fixture.segments] = first[fixture.segments]!;
const options = { maxAngle: fixture.maxAngle, maxTriangles: 10000, maxChecks: 1000000 };

test("stereographic wedge preserves seams, orientation and angular bounds", () => {
  const work = generateStereographicPatch(first, second, options);
  let step = work.next(), progress = 0;
  while (!step.done) { progress++; step = work.next(); }
  expect(progress).toBeGreaterThan(0);
  const { points, indices } = step.value;
  expect(points.slice(0, first.length)).toEqual(first);
  expect(points.slice(first.length, first.length + second.length - 2)).toEqual(second.slice(1, -1));
  for (let i = 0; i < indices.length; i += 3) {
    const [a, b, c] = indices.slice(i, i + 3).map(id => new Vector3(...points[id]!)) as [Vector3, Vector3, Vector3];
    expect(b.clone().sub(a).cross(c.clone().sub(a)).dot(a)).toBeGreaterThan(0);
    for (const [x, y] of [[a, b], [b, c], [c, a]] as const) expect(x.angleTo(y)).toBeLessThanOrEqual(fixture.maxAngle + 1e-6);
    for (const v of [a, b, c]) { expect(v.x).toBeGreaterThanOrEqual(-1e-6); expect(v.y).toBeGreaterThanOrEqual(-1e-6); }
  }
});

test("stereographic wedge supports cancellation and enforces budgets", () => {
  const work = generateStereographicPatch(first, second, options);
  expect(work.next().done).toBe(false);
  expect(work.return(undefined as never).done).toBe(true);
  expect(() => [...generateStereographicPatch(first, second, { ...options, maxTriangles: 1 })]).toThrow();
  expect(() => [...generateStereographicPatch(first, second, { ...options, maxChecks: 1 })]).toThrow();
});


test("offset small-circle arcs remain inside their projected wedge in either order", () => {
  const origin = [0.7, -0.3] as const;
  const directions = [[0.8, 0.6], [-0.5, 0.8660254037844386]] as const;
  const unproject = (x: number, y: number): SphereCutVector => {
    const d = 1 + x * x + y * y;
    return [Math.fround(2 * x / d), Math.fround(2 * y / d), Math.fround((d - 2) / d)];
  };
  const arc = (direction: readonly number[]) => Array.from({ length: 33 }, (_, i) => {
    if (i === 32) return [0, 0, 1] as SphereCutVector;
    const radius = Math.tan(Math.PI * i / 64);
    return unproject(origin[0] + direction[0]! * radius, origin[1] + direction[1]! * radius);
  });
  const a = arc(directions[0]), b = arc(directions[1]);
  for (const [left, right] of [[a, b], [b, a]]) {
    const result = generateStereographicPatch(left!, right!, { ...options, maxAngle: 0.4 });
    let step = result.next();
    while (!step.done) step = result.next();
    for (const p of step.value.points) {
      if (p[2] > 0.999999) continue;
      const x = p[0] / (1 - p[2]) - origin[0], y = p[1] / (1 - p[2]) - origin[1];
      expect(directions[0][0] * y - directions[0][1] * x).toBeGreaterThan(-2e-3);
      expect(x * directions[1][1] - y * directions[1][0]).toBeGreaterThan(-2e-3);
    }
  }
});
