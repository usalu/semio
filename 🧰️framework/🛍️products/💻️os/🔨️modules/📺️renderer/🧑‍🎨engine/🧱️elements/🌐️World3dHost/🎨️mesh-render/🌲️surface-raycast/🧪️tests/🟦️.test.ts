import { describe, expect, it } from "vitest";
import { BoxGeometry, InstancedMesh, Matrix4, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import fixture from "./🔣️.json";
import { worldInstancedRaycast } from "../🟦️.ts";

describe("instanced surface raycast", () => {
  it("agrees with Three on the hit instance", () => {
    const mesh = new InstancedMesh(new BoxGeometry(), new MeshBasicMaterial(), 2);
    mesh.setMatrixAt(0, new Matrix4());
    mesh.setMatrixAt(1, new Matrix4().makeTranslation(3, 0, 0));
    mesh.updateMatrixWorld();
    for (const [index, origin] of fixture.origins.entries()) {
      const ray = new Raycaster(new Vector3(...origin as [number, number, number]), new Vector3(0, 0, -1));
      mesh.raycast = InstancedMesh.prototype.raycast;
      const native = ray.intersectObject(mesh).map(hit => hit.instanceId);
      mesh.raycast = worldInstancedRaycast;
      const actual = ray.intersectObject(mesh).map(hit => hit.instanceId);
      expect(actual).toEqual(native);
      expect([...new Set(actual)]).toEqual(fixture.expected[index]);
    }
  });
});
