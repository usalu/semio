import { expect, test } from "bun:test";
import { Box3, Matrix4, OrthographicCamera, Vector3 } from "three";
import { focusPreviewBounds, type Camera, type Point } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";

test("the fitted IFC viewport matches independently projected bounds at local and survey coordinates", () => {
  const width = 840, height = 560, radius = 30;
  for (const center of [[0, 0, 0], [1e9 + .1, -2e9 + .5, 3e9 + .2]] as Point[]) {
    const bounds = {
      min: center.map((v, i) => v + [13, -9, 3][i]!) as Point,
      max: center.map((v, i) => v + [16, -5, 8][i]!) as Point,
    };
    for (const [yaw, pitch] of [[0, Math.PI / 2], [.7, .5]]) {
      const current: Camera = { yaw: yaw!, pitch: pitch!, zoom: 2, panX: -0.3, panY: .7 };
      const camera = focusPreviewBounds({ center, radius }, current, bounds, width, height)!;
      expect([camera.yaw, camera.pitch]).toEqual([current.yaw, current.pitch]);
      const short = Math.min(width, height), unit = radius / (short * 0.35 * camera.zoom);
      const x = -camera.panX * short * unit, y = camera.panY * short * unit;
      const three = new OrthographicCamera(x - width * unit / 2, x + width * unit / 2, y + height * unit / 2, y - height * unit / 2, .1, 200);
      const target = new Vector3(...center);
      const direction = new Vector3(Math.sin(camera.yaw) * Math.cos(camera.pitch), Math.cos(camera.yaw) * Math.cos(camera.pitch), Math.sin(camera.pitch));
      three.position.copy(target).addScaledVector(direction, -100);
      three.up.set(-Math.sin(camera.pitch) * Math.sin(camera.yaw), -Math.sin(camera.pitch) * Math.cos(camera.yaw), Math.cos(camera.pitch));
      three.lookAt(target);
      three.updateMatrixWorld();
      const projection = new Matrix4().multiplyMatrices(three.projectionMatrix, three.matrixWorldInverse);
      const screen = new Box3(new Vector3(...bounds.min), new Vector3(...bounds.max)).applyMatrix4(projection);
      expect(screen.getCenter(new Vector3()).x).toBeCloseTo(0, 5);
      expect(screen.getCenter(new Vector3()).y).toBeCloseTo(0, 5);
      const size = screen.getSize(new Vector3());
      expect(Math.max(size.x, size.y)).toBeCloseTo(1.6, 5);
    }
  }
});
