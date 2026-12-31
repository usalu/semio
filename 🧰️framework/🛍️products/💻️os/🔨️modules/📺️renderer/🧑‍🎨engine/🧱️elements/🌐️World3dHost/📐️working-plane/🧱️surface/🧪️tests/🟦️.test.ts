import { expect, test } from "bun:test";
import { Plane, Ray, Vector3 } from "three";
import { raycastSurfaces } from "../🟦️.ts";
import fixture from "./visible-surface.json" with { type: "json" };

test.each(fixture.cases)("$id", ({ origin, instances, cut, hit }) => {
  const ray = new Ray(new Vector3().fromArray(origin), new Vector3(0, 0, -1));
  const section = cut === null ? null : new Plane(new Vector3().fromArray(cut), cut[3]!);
  const data = { positions: fixture.positions, normals: [], indices: [0, 1, 2] };
  const draws = instances.map(instance => ({ ...instance, meshId: "triangle", x: 0 }));
  const [a, b, c] = [0, 3, 6].map(offset => new Vector3().fromArray(fixture.positions, offset)) as [Vector3, Vector3, Vector3];
  const oracle = draws.filter(instance => !("disabled" in instance && instance.disabled) && !("provisional" in instance && instance.provisional)).flatMap(({ z }) => {
    const lift = new Vector3(0, 0, z);
    const point = ray.intersectTriangle(a.clone().add(lift), b.clone().add(lift), c.clone().add(lift), false, new Vector3());
    return point && (!section || section.distanceToPoint(point) >= 0) ? [point] : [];
  }).sort((left, right) => left.distanceToSquared(ray.origin) - right.distanceToSquared(ray.origin));
  expect<readonly number[] | null>(oracle[0]?.toArray() ?? null).toEqual(hit);
  expect<readonly number[] | null>(raycastSurfaces(ray, draws, [{ id: "triangle", data }], section)).toEqual(hit);
});
