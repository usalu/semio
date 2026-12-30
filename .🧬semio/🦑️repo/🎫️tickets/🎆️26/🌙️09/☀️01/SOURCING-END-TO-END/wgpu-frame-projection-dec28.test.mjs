import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { PerspectiveCamera, Plane, Raycaster, Vector2, Vector3 } from 'three';
import { sceneFrameFov } from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📷️scene-media/🟦️.ts';

const sample = JSON.parse(readFileSync(new URL('../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🧪️tests/🧫️fixtures/frame-projection.json', import.meta.url), 'utf8'));
const close = (a, b) => assert.ok(Math.abs(a-b) < 1e-10, `expected ${a} ≈ ${b}`);
for (const row of sample.cases) {
  const effective = sceneFrameFov(sample.authoredFovDegrees, sample.frameAspect, row.aspect);
  close(effective, row.effectiveFovDegrees);
  const camera = new PerspectiveCamera(effective, row.aspect, sample.near, sample.far);
  camera.position.fromArray(sample.camera);
  camera.lookAt(new Vector3().fromArray(sample.target));
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld(true);
  const projected = new Vector3().fromArray(sample.point).project(camera);
  close(projected.x, row.ndc[0]);
  close(projected.y, row.ndc[1]);
  const ray = new Raycaster();
  ray.setFromCamera(new Vector2(...row.ndc), camera);
  const hit = ray.ray.intersectPlane(new Plane(new Vector3(0,0,1), 0), new Vector3());
  assert.ok(hit);
  sample.point.forEach((value, index) => close(hit.getComponent(index), value));
}
for (const row of sample.sourceAspectCases) {
  const effective = sceneFrameFov(sample.authoredFovDegrees, sample.frameAspect, row.sourceAspect);
  close(effective, row.effectiveFovDegrees);
  const camera = new PerspectiveCamera(effective, row.sourceAspect, sample.near, sample.far);
  camera.position.fromArray(sample.camera);
  camera.lookAt(new Vector3().fromArray(sample.target));
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld(true);
  const projected = new Vector3().fromArray(sample.point).project(camera);
  close(projected.x, row.ndc[0]);
  close(projected.y, row.ndc[1]);
  const display = { width: row.displayAspect * 600, height: 600 };
  const screen = [(projected.x + 1) * display.width / 2, (1 - projected.y) * display.height / 2];
  const ray = new Raycaster();
  ray.setFromCamera(new Vector2(2 * screen[0] / display.width - 1, 1 - 2 * screen[1] / display.height), camera);
  const hit = ray.ray.intersectPlane(new Plane(new Vector3(0,0,1), 0), new Vector3());
  assert.ok(hit);
  sample.point.forEach((value, index) => close(hit.getComponent(index), value));
  const wrong = camera.clone();
  wrong.aspect = row.displayAspect;
  wrong.updateProjectionMatrix();
  assert.ok(Math.abs(new Vector3().fromArray(sample.point).project(wrong).x - row.ndc[0]) > 0.01);
}
close(sceneFrameFov(sample.authoredFovDegrees, 0, 1), sample.authoredFovDegrees);
close(sceneFrameFov(sample.authoredFovDegrees, sample.frameAspect, 0), sample.authoredFovDegrees);
console.log('five resize and two source-aspect projections and ray picks passed');
