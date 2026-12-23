import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import fixture from "../🧫️fixtures/plane-cuts/🔣️.json";
import sphere from "../🧫️fixtures/split-sphere/🔣️.json";
import { buildShape, type ShapeSpec } from "../🔬️differential/🟦️";

type Vec = [number, number, number];
type Mesh = { numProp: number; triVerts: Uint32Array; vertProperties: Float32Array };

/** 🧮️ Regions and area of the triangles of `mesh` lying on the plane `point · normal = offset`, joined through shared vertices. */
function onPlane(mesh: Mesh, normal: Vec, offset: number) {
  const parent = new Map<number, number>();
  const find = (vertex: number): number => {
    const next = parent.get(vertex) ?? vertex;
    return next === vertex ? vertex : find(next);
  };
  const point = (vertex: number) => [0, 1, 2].map((axis) => mesh.vertProperties[vertex * mesh.numProp + axis]!) as Vec;
  let area = 0;
  const seen = new Set<number>();
  for (let index = 0; index < mesh.triVerts.length; index += 3) {
    const triangle = [mesh.triVerts[index]!, mesh.triVerts[index + 1]!, mesh.triVerts[index + 2]!];
    const [a, b, c] = triangle.map(point) as [Vec, Vec, Vec];
    if ([a, b, c].some((p) => Math.abs(p[0] * normal[0] + p[1] * normal[1] + p[2] * normal[2] - offset) > 1e-5)) continue;
    const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    area += 0.5 * Math.hypot(u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!);
    for (const vertex of triangle) {
      seen.add(vertex);
      parent.set(find(vertex), find(triangle[0]!));
    }
  }
  return { faces: new Set([...seen].map(find)).size, area };
}

test("manifold-3d reproduces every split side and section of the plane-cuts fixture", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  const near = (id: string, got: number, want: number) => expect([id, Math.abs(got - want) <= fixture.tolerance.relative * Math.max(1, want)]).toEqual([id, true]);
  for (const row of fixture.cases) {
    const length = Math.hypot(...row.normal);
    const normal = row.normal.map((axis) => axis / length) as Vec;
    const offset = row.origin.reduce((sum, value, axis) => sum + value * normal[axis]!, 0);
    const solid = buildShape(wasm, row.solid as ShapeSpec, fixture.circularSegments);
    const [positive, negative] = solid.splitByPlane(normal, offset);
    try {
      for (const [half, expected] of [[positive, row.positive], [negative, row.negative]] as const) {
        if (!expected) {
          expect([row.id, half.volume() < 1e-6]).toEqual([row.id, true]);
          continue;
        }
        near(row.id, half.volume(), expected.volume);
        near(row.id, half.surfaceArea(), expected.area);
      }
      const section = onPlane((row.positive ? positive : negative).getMesh(), normal, offset);
      expect([row.id, section.faces]).toEqual([row.id, row.section.faces]);
      near(row.id, section.area, row.section.area);
    } finally {
      negative.delete();
      positive.delete();
      solid.delete();
    }
  }
}, 120000);

test("manifold-3d reproduces the combinations of split sphere halves", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  const whole = wasm.Manifold.sphere(sphere.radius, sphere.circularSegments);
  const [positive, negative] = whole.splitByPlane(sphere.normal as Vec, 0);
  const near = (id: string, got: number, want: number) => expect([id, Math.abs(got - want) <= sphere.tolerance.relative * want]).toEqual([id, true]);
  try {
    for (const row of sphere.cases) {
      const result = row.operation === "fuse" ? positive.add(negative) : row.operation === "cut" ? whole.subtract(negative) : whole.intersect(positive);
      try {
        near(row.id, result.volume(), row.volume);
        near(row.id, result.surfaceArea(), row.area);
      } finally {
        result.delete();
      }
    }
  } finally {
    negative.delete();
    positive.delete();
    whole.delete();
  }
}, 120000);
