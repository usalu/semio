import type { World3dWorkingPlane } from "../../🔭️scene-schema/🟦️.ts";
import { expect, test } from "bun:test";
import { OrthographicCamera, PerspectiveCamera, Plane, Raycaster, Vector2, Vector3 } from "three";
import { raycastWorkingPlane } from "../../📐️working-plane/🟦️.ts";
import fixture from "../🧫️fixtures/working-plane.json";

const { width, height } = fixture.viewport;
const rect = { left: 0, top: 0, width, height } as DOMRect;
const { position, target, up, fov, halfHeight } = fixture.camera;

const cameras = {
  perspective: () => new PerspectiveCamera(fov, width / height, 0.1, 1000),
  orthographic: () => new OrthographicCamera((-halfHeight * width) / height, (halfHeight * width) / height, halfHeight, -halfHeight, 0.1, 1000),
};

for (const [projection, make] of Object.entries(cameras))
  for (const row of fixture.cases)
    test(`${projection}: ${row.id} matches Three.js`, () => {
      const camera = make();
      camera.position.fromArray(position);
      camera.up.fromArray(up);
      camera.lookAt(new Vector3().fromArray(target));
      camera.updateMatrixWorld();
      camera.updateProjectionMatrix();
      const plane = row.plane as unknown as World3dWorkingPlane;
      const pick = raycastWorkingPlane(row.pointer[0]!, row.pointer[1]!, rect, camera, plane);
      if (!row.hit) {
        if (projection === "perspective" || row.id === "grazing") expect(pick).toBeNull();
        return;
      }
      const normal = new Vector3(...plane.xAxis).cross(new Vector3(...plane.yAxis)).normalize();
      const reference = (x: number, y: number) => {
        const ray = new Raycaster();
        ray.setFromCamera(new Vector2((x / width) * 2 - 1, 1 - (y / height) * 2), camera);
        return ray.ray.intersectPlane(new Plane().setFromNormalAndCoplanarPoint(normal, new Vector3(...plane.origin)), new Vector3())!;
      };
      const [x, y] = row.pointer as [number, number];
      const expected = reference(x, y);
      for (let axis = 0; axis < 3; axis++) expect(pick!.position[axis]!).toBeCloseTo(expected.getComponent(axis), 6);
      expect(pick!.unitsPerPixel).toBeCloseTo(Math.min(reference(x + 1, y).distanceTo(expected), reference(x, y + 1).distanceTo(expected)), 6);
    });
