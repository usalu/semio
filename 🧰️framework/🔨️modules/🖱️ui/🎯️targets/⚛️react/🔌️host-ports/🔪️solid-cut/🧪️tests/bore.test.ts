/** 🧪️ Checks a box bore against neutral analytic values and Three.js vector arithmetic. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { Vector3 } from "three";
import { generateBoxBore } from "../🕳️box-bore/🟦️.ts";
import { solidFaces } from "../🟦️.ts";
import fixture from "./bore.json";

const point = (p: number[]): [number, number, number] => [p[0]!, p[1]!, p[2]!];
const stock = { lower: point(fixture.lower), upper: point(fixture.upper) };
const cutter = { center: point(fixture.center), axis: 2 as const, radius: fixture.radius, min: fixture.min, max: fixture.max };

test("sampled bore is closed and converges to analytic area and volume", () => {
  for (const axis of [0, 1, 2] as const) {
    const bounds = axis === 2 ? stock : axis === 1 ? { lower: [-2, -1, -2] as const, upper: [2, 1, 2] as const } : { lower: [-1, -2, -2] as const, upper: [1, 2, 2] as const };
    const job = generateBoxBore(bounds, { ...cutter, axis }, { maxAngle: Math.PI / 512, maxTriangles: 50000 });
    let step = job.next(); while (!step.done) step = job.next();
    const mesh = step.value, indices = [...mesh.subjectIndices, ...mesh.cutterIndices];
    const vector = (index: number) => new Vector3(...mesh.positions.slice(index * 3, index * 3 + 3) as [number, number, number]);
    const triangles = [];
    let volume = 0, area = 0;
    for (let i = 0; i < indices.length; i += 3) {
      const [a, b, c] = indices.slice(i, i + 3).map(vector) as [Vector3, Vector3, Vector3];
      volume += a.dot(b.clone().cross(c)) / 6;
      area += b.clone().sub(a).cross(c.clone().sub(a)).length() / 2;
      triangles.push({ points: [a.toArray(), b.toArray(), c.toArray()] as [[number, number, number], [number, number, number], [number, number, number]], source: 0 });
    }
    expect(volume).toBeCloseTo(fixture.volume, 4);
    expect(area).toBeCloseTo(fixture.area, 4);
    const check = solidFaces(triangles); let result = check.next(); while (!result.done) result = check.next();
    expect(result.value.length).toBe(triangles.length);
  }
});

test("rejects touching and under-budget bores", () => {
  expect(() => generateBoxBore(stock, { ...cutter, center: [1.5, 0, 0] }, { maxAngle: 0.1, maxTriangles: 10000 }).next()).toThrow();
  expect(() => generateBoxBore(stock, { ...cutter, min: -1 }, { maxAngle: 0.1, maxTriangles: 10000 }).next()).toThrow();
  expect(() => generateBoxBore(stock, cutter, { maxAngle: 0.01, maxTriangles: 10 }).next()).toThrow();
});

test("off-center bore retains the exact descriptor and can be cancelled", () => {
  const offset = { ...cutter, center: [0.35, -0.2, 0] as const };
  const job = generateBoxBore(stock, offset, { maxAngle: Math.PI / 64, maxTriangles: 10000 });
  let step = job.next(); expect(step.done).toBe(false);
  while (!step.done) step = job.next();
  expect(step.value.bore).toEqual({ ...stock, center: offset.center, axis: 2, radius: 0.5 });
  const cancelled = generateBoxBore(stock, offset, { maxAngle: Math.PI / 64, maxTriangles: 10000 });
  expect(cancelled.next().done).toBe(false);
  expect(cancelled.return(undefined as never).done).toBe(true);
});

test("matches Manifold's independently subtracted polygonal cylinder", async () => {
  const wasm = await loadManifold(); wasm.setup();
  const box = wasm.Manifold.cube([4, 4, 2], true);
  const cylinder = wasm.Manifold.cylinder(4, 0.5, 0.5, 128, true);
  const expected = box.subtract(cylinder);
  try {
    const job = generateBoxBore(stock, cutter, { maxAngle: Math.PI / 64, maxTriangles: 10000 });
    let step = job.next(); while (!step.done) step = job.next();
    const mesh = step.value, indices = [...mesh.subjectIndices, ...mesh.cutterIndices];
    const vector = (index: number) => new Vector3(...mesh.positions.slice(index * 3, index * 3 + 3) as [number, number, number]);
    let volume = 0, area = 0;
    for (let i = 0; i < indices.length; i += 3) {
      const [a, b, c] = indices.slice(i, i + 3).map(vector) as [Vector3, Vector3, Vector3];
      volume += a.dot(b.clone().cross(c)) / 6;
      area += b.clone().sub(a).cross(c.clone().sub(a)).length() / 2;
    }
    expect(volume).toBeCloseTo(expected.volume(), 5);
    expect(area).toBeCloseTo(expected.surfaceArea(), 5);
  } finally { expected.delete(); cylinder.delete(); box.delete(); }
});
