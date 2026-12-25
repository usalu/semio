import { expect, test } from "bun:test";
import { BoxGeometry, Mesh, Raycaster, Vector3 } from "three";
import { worldInstanceMeshRaycast, worldInstanceSurfaceAnswers } from "../../🔗️instance-selection/🟦️.ts";
import fixture from "./surface-answers.json";

test("a surface is hit while it is picked or painted, never while it is locked or provisional", () => {
  const mesh = new Mesh(new BoxGeometry(1, 1, 1));
  const native = mesh.raycast;
  const ray = new Raycaster(new Vector3(0, 0, 2), new Vector3(0, 0, -1));
  for (const { answers, ...instance } of fixture) {
    mesh.raycast = worldInstanceMeshRaycast(worldInstanceSurfaceAnswers(instance), native);
    expect(ray.intersectObject(mesh).length > 0).toBe(answers);
  }
});
