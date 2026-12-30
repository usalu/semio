import assert from "node:assert/strict";
import { Vector3 } from "three";

export function verifyTetrahedronTriangles(triangles, expected) {
  const vertices = expected.previewVerticesMetresYUp.map(([x, y, z]) => new Vector3(x, y, z));
  const points = triangles.flat();
  assert.ok(points.every(point => vertices.some(vertex => point.distanceTo(vertex) < 1e-8)));
  assert.ok(vertices.every(vertex => points.some(point => point.distanceTo(vertex) < 1e-8)));
  const [reference] = vertices;
  const volume = triangles.reduce((total, [a, b, c]) =>
    total + a.clone().sub(reference).dot(b.clone().sub(reference).cross(c.clone().sub(reference))) / 6, 0);
  assert.ok(Math.abs(volume - expected.volumeCubicMetres) < 1e-14);
}
