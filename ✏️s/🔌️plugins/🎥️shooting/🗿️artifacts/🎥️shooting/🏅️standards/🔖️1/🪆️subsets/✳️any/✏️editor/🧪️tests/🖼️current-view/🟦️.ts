/** 🖼️ "Use current view" against three.js: a shot with the scene camera shows what the frame guide of the 3D view holds. */
import { expect, test } from "bun:test";
import { OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
import fixture from "../🧫️fixtures/🧫️current-view/🔣️.json";

const build = (pose: (typeof fixture.projections)[number]["view"], { width, height }: { width: number; height: number }) => {
  const camera = pose.projection === "orthographic" ? new OrthographicCamera(width / -2, width / 2, height / 2, height / -2, 0.1, 10_000) : new PerspectiveCamera(pose.fov, width / height, 0.1, 10_000);
  camera.up.fromArray(pose.up);
  camera.position.fromArray(pose.position);
  camera.lookAt(...(pose.target as [number, number, number]));
  camera.zoom = pose.zoom;
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld(true);
  return camera;
};

for (const row of fixture.projections) {
  test(`shooting current view: ${row.name}`, () => {
    const view = build(row.view, row.canvas), shot = build(row.shot, row.sheet);
    const guide = (row.canvas.width / row.canvas.height) / (row.sheet.width / row.sheet.height);
    expect(guide).toBeGreaterThanOrEqual(1);
    row.points.forEach((point, index) => {
      const seen = new Vector3(...(point as [number, number, number])).project(view);
      const drawn = new Vector3(...(point as [number, number, number])).project(shot);
      expect(drawn.x).toBeCloseTo(row.frame[index]![0]!, 9);
      expect(drawn.y).toBeCloseTo(row.frame[index]![1]!, 9);
      expect(seen.x * guide).toBeCloseTo(drawn.x, 9);
      expect(seen.y).toBeCloseTo(drawn.y, 9);
    });
  });
}
