import { expect, test } from "bun:test";
import { applyProps } from "@react-three/fiber";
import { BoxGeometry, BufferGeometry, LineSegments, Mesh, Points, Raycaster, Vector3 } from "three";
import { worldInstanceMeshRaycast } from "../../🔗️instance-selection/🟦️.ts";
import fixture from "./raycast-toggle.json";

const point = new Vector3(0, 0, 0);
const targets = [
  new Mesh(new BoxGeometry(1, 1, 1)),
  new LineSegments(new BufferGeometry().setFromPoints([new Vector3(-1, 0, 0), new Vector3(1, 0, 0)])),
  new Points(new BufferGeometry().setFromPoints([point])),
];

for (const target of targets) {
  test(`the mounted ${target.type} raycast resumes after picking is blocked`, () => {
    const nativeRaycast = target.raycast;
    const ray = new Raycaster(new Vector3(0, 0, 2), new Vector3(0, 0, -1));
    for (const { enabled, hit } of fixture) {
      applyProps(target, { raycast: worldInstanceMeshRaycast(enabled, nativeRaycast) });
      expect(ray.intersectObject(target).length > 0).toBe(hit);
    }
    target.geometry.dispose();
    for (const material of [target.material].flat()) material.dispose();
  });
}
