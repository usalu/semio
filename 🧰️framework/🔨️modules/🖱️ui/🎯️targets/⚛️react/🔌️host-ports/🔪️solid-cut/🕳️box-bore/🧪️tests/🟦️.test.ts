/** 🧪️ Checks blind bores against analytic and independent Manifold solids. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { Vector3 } from "three";
import { generateBoxBlindBore } from "../🟦️.ts";
import { solidFaces } from "../../🟦️.ts";
import fixture from "./🔣️.json";

const stock = { lower: [-2, -2, -1] as const, upper: [2, 2, 1] as const };
const options = { maxAngle: Math.PI / 512, maxTriangles: 50000 };

test("blind bores retain closed oriented shells and analytic measures", () => {
  for (const axis of [0, 1, 2] as const) for (const open of ["lower", "upper"] as const) {
    const lower = [-2, -2, -2] as [number, number, number], upper = [2, 2, 2] as [number, number, number];
    lower[axis] = -1; upper[axis] = 1;
    const center = [0.2, -0.3, 0.1] as [number, number, number];
    const cutter = { center, axis, radius: fixture.radius, min: open === "lower" ? -2 : 0, max: open === "lower" ? 0 : 2 };
    const job = generateBoxBlindBore({ lower, upper }, cutter, options);
    let step = job.next(); while (!step.done) step = job.next();
    const mesh = step.value, indices = [...mesh.subjectIndices, ...mesh.cutterIndices];
    expect(mesh.bore.open).toBe(open);
    expect(mesh.bore.min).toBe(open === "lower" ? -1 : 0);
    expect(mesh.bore.max).toBe(open === "lower" ? 0 : 1);
    const vector = (index: number) => new Vector3(...mesh.positions.slice(index * 3, index * 3 + 3) as [number, number, number]);
    let volume = 0, area = 0;
    const triangles = [];
    const vertices = new Set<number>(), edges = new Set<string>();
    for (let i = 0; i < indices.length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = indices[i + j]!, b = indices[i + (j + 1) % 3]!;
        vertices.add(a); edges.add(a < b ? `${a}:${b}` : `${b}:${a}`);
      }
      const [a, b, c] = indices.slice(i, i + 3).map(vector) as [Vector3, Vector3, Vector3];
      volume += a.dot(b.clone().cross(c)) / 6;
      area += b.clone().sub(a).cross(c.clone().sub(a)).length() / 2;
      triangles.push({ points: [a.toArray(), b.toArray(), c.toArray()] as [[number, number, number], [number, number, number], [number, number, number]], source: 0 });
    }
    expect(volume).toBeCloseTo(fixture.volume, 4);
    expect(area).toBeCloseTo(fixture.area, 4);
    expect(vertices.size - edges.size + triangles.length).toBe(2);
    const check = solidFaces(triangles); let result = check.next(); while (!result.done) result = check.next();
    expect(result.value.length).toBe(triangles.length);
  }
});

test("matches a Manifold blind cylinder difference", async () => {
  const wasm = await loadManifold(); wasm.setup();
  const box = wasm.Manifold.cube([4, 4, 2], true);
  const cylinder = wasm.Manifold.cylinder(4, 0.5, 0.5, 128, false);
  const expected = box.subtract(cylinder);
  try {
    const job = generateBoxBlindBore(stock, { center: [0, 0, 0], axis: 2, radius: 0.5, min: 0, max: 4 }, { maxAngle: Math.PI / 64, maxTriangles: 10000 });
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

test("rejects tangent, through, internal and under-budget cuts", () => {
  const c = { center: [0, 0, 0] as const, axis: 2 as const, radius: .5, min: 0, max: 2 };
  for (const edit of [{ min: -2, max: 2 }, { min: -.5, max: .5 }, { min: -1, max: 2 }, { min: 0, max: 1 }, { center: [1.5, 0, 0] as const }]) expect(() => generateBoxBlindBore(stock, { ...c, ...edit }, options).next()).toThrow();
  expect(() => generateBoxBlindBore(stock, c, { maxAngle: 0.01, maxTriangles: 10 }).next()).toThrow();
  const job = generateBoxBlindBore(stock, c, options); expect(job.next().done).toBe(false); expect(job.return(undefined as never).done).toBe(true);
});
