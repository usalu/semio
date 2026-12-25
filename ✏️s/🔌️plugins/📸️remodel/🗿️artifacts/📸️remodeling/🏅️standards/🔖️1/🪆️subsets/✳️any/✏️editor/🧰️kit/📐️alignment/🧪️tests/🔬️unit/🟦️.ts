/** 🧪️ mathjs (third-party) finds the same ground normal: the smallest eigenvector of the ground points' covariance. */
import { expect, test } from "bun:test";
import { eigs, matrix } from "mathjs";
import { Box3, Vector3 } from "three";
import table from "../../🧫️fixtures/🔣️.json";

const planeNormal = (points: number[][]) => {
  const centre = [0, 1, 2].map((axis) => points.reduce((sum, point) => sum + point[axis]!, 0) / points.length);
  const covariance = [0, 1, 2].map((i) => [0, 1, 2].map((j) => points.reduce((sum, point) => sum + (point[i]! - centre[i]!) * (point[j]! - centre[j]!), 0)));
  const solved = eigs(matrix(covariance));
  const smallest = solved.eigenvectors.reduce((best, next) => (Number(next.value) < Number(best.value) ? next : best));
  return (smallest.vector as { toArray(): number[] }).toArray();
};

test("the fixture's up direction is the ground's smallest eigenvector", () => {
  const normal = planeNormal(table.ground);
  const cosine = Math.abs(normal.reduce((sum, part, axis) => sum + part * table.up[axis]!, 0));
  expect(cosine).toBeGreaterThan(0.999);
});

test("a cloud that starts at its centroid has the fixture's normal", () => {
  const { points, normal } = table.centroidFirst;
  const found = planeNormal(points);
  expect(Math.abs(found.reduce((sum, part, axis) => sum + part * normal[axis]!, 0))).toBeCloseTo(1, 9);
});

test("the flat cloud's region is three.js's box with its margin and least thickness", () => {
  const box = new Box3().setFromPoints(table.flat.points.map(([x, y, z]) => new Vector3(x, y, z)));
  box.expandByVector(box.getSize(new Vector3()).multiplyScalar(0.1));
  const size = box.getSize(new Vector3());
  const least = Math.max(size.x, size.y, size.z) * 0.05;
  box.expandByVector(new Vector3(Math.max(0, least - size.x), Math.max(0, least - size.y), Math.max(0, least - size.z)).multiplyScalar(0.5));
  box.min.toArray().forEach((value, axis) => expect(value).toBeCloseTo(table.flat.low[axis]!, 9));
  box.max.toArray().forEach((value, axis) => expect(value).toBeCloseTo(table.flat.high[axis]!, 9));
});
