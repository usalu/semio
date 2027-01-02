/** 🎯️ An accelerated index belongs to the full mesh, including its indices. */
import { expect, test } from "bun:test";
import { Ray, Triangle, Vector3 } from "three";
import { raycastSurfaceHit } from "../../📐️working-plane/🧱️surface/🟦️.ts";
import { WORLD_BVH_TRIANGLES } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { worldSurfaceIndexV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import fixture from "./shared-positions.json";

test("shared vertex storage does not share a different topology's surface index", async () => {
  const positions = fixture.positions;
  const repeat = (face: number[]) => Array.from({ length: WORLD_BVH_TRIANGLES }, () => face).flat();
  const first = { positions, indices: repeat(fixture.first), normals: [] };
  const second = { positions, indices: repeat(fixture.second), normals: [] };
  const ray = new Ray(new Vector3().fromArray(fixture.origin), new Vector3().fromArray(fixture.direction));
  const triangle = new Triangle(...fixture.second.map((i) => new Vector3().fromArray(positions, i * 3)) as [Vector3, Vector3, Vector3]);
  expect(ray.intersectTriangle(triangle.a, triangle.b, triangle.c, false, new Vector3())).toBeNull();
  expect(raycastSurfaceHit(ray, [{ id: "first", meshId: "first" }], [{ id: "first", data: first }], null)?.id).toBe("first");
  await worldSurfaceIndexV1(positions, 0, () => ({ positions, indices: first.indices })).ready();
  const instances = [{ id: "part", meshId: "other" }];
  const meshes = [{ id: "other", data: second }];
  expect(raycastSurfaceHit(ray, instances, meshes, null)).toBeNull();
  await worldSurfaceIndexV1(second, 0, () => ({ positions, indices: second.indices })).ready();
  expect(raycastSurfaceHit(ray, instances, meshes, null)).toBeNull();
}, 20000);
