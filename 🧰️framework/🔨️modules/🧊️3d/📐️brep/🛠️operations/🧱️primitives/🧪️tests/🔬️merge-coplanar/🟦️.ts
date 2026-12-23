import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import fixture from "../🧫️fixtures/merge-coplanar/🔣️.json";

type Vec = [number, number, number];

/** 🧭️ Unit normal of a triangle. */
function normal([a, b, c]: [Vec, Vec, Vec]): Vec {
  const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
  const n: Vec = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
  const length = Math.hypot(...n);
  return [n[0] / length, n[1] / length, n[2] / length];
}

/** 🧮️ Groups of edge-adjacent coplanar triangles of a closed mesh. */
function planarGroups(points: Vec[], triangles: number[][]) {
  const parent = triangles.map((_, index) => index);
  const find = (index: number): number => (parent[index] === index ? index : find(parent[index]!));
  const owner = new Map<string, number>();
  triangles.forEach((triangle, index) => triangle.forEach((from, corner) => owner.set(`${from}:${triangle[(corner + 1) % 3]}`, index)));
  const normals = triangles.map((triangle) => normal(triangle.map((index) => points[index]!) as [Vec, Vec, Vec]));
  triangles.forEach((triangle, index) =>
    triangle.forEach((from, corner) => {
      const other = owner.get(`${triangle[(corner + 1) % 3]}:${from}`)!;
      if (normals[index]!.reduce((sum, value, axis) => sum + value * normals[other]![axis]!, 0) > 1 - 1e-9) parent[find(index)] = find(other);
    }),
  );
  return new Set(triangles.map((_, index) => find(index))).size;
}

test("manifold-3d reproduces the volume, area and planar face count of the merge-coplanar fixture", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  for (const row of fixture.cases) {
    const mesh = new wasm.Mesh({ numProp: 3, vertProperties: new Float32Array(row.points.flat()), triVerts: new Uint32Array(row.triangles.flat()) });
    const solid = new wasm.Manifold(mesh);
    try {
      expect([row.id, Math.abs(solid.volume() - row.volume) < 1e-5]).toEqual([row.id, true]);
      expect([row.id, Math.abs(solid.surfaceArea() - row.area) < 1e-5]).toEqual([row.id, true]);
      expect([row.id, planarGroups(row.points as Vec[], row.triangles)]).toEqual([row.id, row.faces]);
      expect([row.id, row.faces < row.triangles.length]).toEqual([row.id, row.merged]);
    } finally {
      solid.delete();
    }
  }
});
