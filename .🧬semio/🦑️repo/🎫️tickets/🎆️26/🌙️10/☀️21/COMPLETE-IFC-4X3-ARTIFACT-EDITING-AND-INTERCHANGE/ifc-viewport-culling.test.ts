import { expect, test } from "bun:test";
import { Box3, Matrix4, OrthographicCamera, Vector3 } from "three";
import { projectedBoundsVisible, type Point } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import vector from "./ifc-viewport-culling.json";

test("viewport culling follows the independent orthographic bounds with a stroke margin", () => {
  const { width, height, margin, rows } = vector;
  for (const origin of [[0, 0, 0], vector.worldOrigin]) {
    const camera = new OrthographicCamera(-4, 4, 3, -3, 0.1, 40);
    camera.position.set(origin[0]!, origin[1]!, origin[2]! + 20);
    camera.lookAt(origin[0]!, origin[1]!, origin[2]!);
    camera.updateMatrixWorld();
    const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    const view = new Box3(new Vector3(-1 - 2 * margin / width, -1 - 2 * margin / height, -2),
      new Vector3(1 + 2 * margin / width, 1 + 2 * margin / height, 2));
    for (const row of rows) {
      const min = row.min.map((value, axis) => value + origin[axis]!) as Point;
      const max = row.max.map((value, axis) => value + origin[axis]!) as Point;
      const box = new Box3(new Vector3(...min), new Vector3(...max)).applyMatrix4(projection);
      expect(box.intersectsBox(view)).toBe(row.visible);
      expect(projectedBoundsVisible({ min, max }, point => {
        const projected = new Vector3(...point).project(camera);
        return [(projected.x + 1) * width / 2, (1 - projected.y) * height / 2, projected.z];
      }, width, height, margin)).toBe(row.visible);
    }
  }
});
