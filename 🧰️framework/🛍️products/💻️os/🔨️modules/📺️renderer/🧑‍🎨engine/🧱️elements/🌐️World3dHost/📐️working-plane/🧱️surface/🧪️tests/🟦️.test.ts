import { expect, test } from "bun:test";
import { Matrix4, Plane, Quaternion, Ray, Vector3 } from "three";
import type { WorldInstanceRecord, WorldMeshRecord, WorldMeshData } from "../../../🔭️scene-schema/🟦️.ts";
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

test.each(fixture.topologyCases)("$id", ({ bodyMode, recordMode, indices, hit }) => {
  const ray = new Ray(new Vector3(0.25, 0.25, 4), new Vector3(0, 0, -1));
  const vertices = [0, 3, 6].map(offset => new Vector3().fromArray(fixture.positions, offset).add(new Vector3(0, 0, 1)));
  const mode = recordMode ?? bodyMode ?? "triangles";
  const points = indices.map(index => vertices[index]!);
  const oracle = mode === "triangles" ? ray.intersectTriangle(points[0]!, points[1]!, points[2]!, false, new Vector3()) : null;
  if (mode === "lines") {
    for (let at = 0; at < points.length; at += 2) {
      expect(ray.distanceSqToSegment(points[at]!, points[at + 1]!)).toBeGreaterThan(0);
    }
  }
  if (mode === "points") for (const point of points) expect(ray.distanceSqToPoint(point)).toBeGreaterThan(0);
  expect<readonly number[] | null>(oracle?.toArray() ?? null).toEqual(hit);
  const data: WorldMeshData = { positions: fixture.positions, normals: [], indices, mode: (bodyMode ?? undefined) as WorldMeshData["mode"] };
  const mesh: WorldMeshRecord = { id: "shape", data, mode: (recordMode ?? undefined) as WorldMeshRecord["mode"] };
  expect<readonly number[] | null>(raycastSurfaces(ray, [{ id: "shape", x: 0, z: 1 }], [mesh], null)).toEqual(hit);
});

test("each instance starts from its own transform", () => {
  const { origin, instances, hit } = fixture.mixedTransforms;
  const ray = new Ray(new Vector3().fromArray(origin), new Vector3(0, 0, -1));
  const draws = instances.map(instance => ({ ...instance, meshId: "triangle" })) as WorldInstanceRecord[];
  const data = { positions: fixture.positions, normals: [], indices: [0, 1, 2] };
  const expected = draws.flatMap((instance, index) => {
    const matrix = instance.matrix ? new Matrix4().fromArray(instance.matrix) : new Matrix4().compose(
      new Vector3().fromArray(instance.position ?? [instance.x ?? index, instance.y ?? 0, instance.z ?? 0]),
      new Quaternion().fromArray(instance.rotation ?? [0, 0, 0, 1]),
      new Vector3().fromArray(instance.scale ?? [1, 1, 1]),
    );
    const [a, b, c] = [0, 3, 6].map(offset => new Vector3().fromArray(data.positions, offset).applyMatrix4(matrix));
    const point = ray.intersectTriangle(a!, b!, c!, false, new Vector3());
    return point ? [point] : [];
  }).sort((left, right) => left.distanceToSquared(ray.origin) - right.distanceToSquared(ray.origin));
  expect<readonly number[] | null>(expected[0]?.toArray() ?? null).toEqual(hit);
  expect<readonly number[] | null>(raycastSurfaces(ray, draws, [{ id: "triangle", data }], null)).toEqual(hit);
});
