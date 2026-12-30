import { expect, test } from "bun:test";
import * as THREE from "three";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🎥️projection/🔣️.json";

test("Three.js independently projects the shared perspective fixture", () => {
  const sample = fixture.perspective;
  const camera = new THREE.PerspectiveCamera(sample.fov, sample.width / sample.height, sample.near, sample.far);
  camera.position.fromArray(sample.position); camera.up.fromArray(sample.up); camera.lookAt(new THREE.Vector3().fromArray(sample.target));
  camera.updateProjectionMatrix(); camera.updateMatrixWorld(true);
  for (let i = 0; i < sample.points.length; i++) {
    const point = new THREE.Vector3().fromArray(sample.points[i]).project(camera);
    const actual = [point.x * sample.width / 2, -point.y * sample.height / 2, point.z];
    for (let axis = 0; axis < 3; axis++) expect(actual[axis]).toBeCloseTo(sample.screen[i][axis], 11);
  }
});
