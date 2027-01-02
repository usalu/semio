import { expect, test } from "vitest";
import { Matrix4, Vector3 } from "three";
import fixture from "./affine-boundary.json";
import { worldAffineLocalRayV1 } from "../🍰️sliced-index/🟦️.ts";

for (const row of fixture.cases) test(`affine source boundary: ${row.name}`, () => {
  const ray = { origin: [2, 4, 8] as const, direction: [0.2, -0.3, -1] as const };
  const actual = worldAffineLocalRayV1(row.matrix, ray);
  if (!row.accepted) { expect(actual).toBeNull(); return; }
  expect(actual).not.toBeNull();
  const matrix = new Matrix4().fromArray(row.matrix);
  for (const t of [0, 1, 5]) {
    const local = new Vector3(...actual!.origin).addScaledVector(new Vector3(...actual!.direction), t).applyMatrix4(matrix);
    const world = new Vector3(...ray.origin).addScaledVector(new Vector3(...ray.direction), t);
    expect(local.distanceTo(world)).toBeLessThan(1e-10);
  }
});

test("nonfinite or incomplete transforms and rays refuse", () => {
  const ray = { origin: [0, 0, 1] as const, direction: [0, 0, -1] as const };
  const matrix = new Matrix4().elements;
  expect(worldAffineLocalRayV1(matrix.slice(0, 15), ray)).toBeNull();
  const bad = matrix.slice(); bad[12] = Infinity;
  expect(worldAffineLocalRayV1(bad, ray)).toBeNull();
  expect(worldAffineLocalRayV1(matrix, { ...ray, origin: [NaN, 0, 1] })).toBeNull();
});
