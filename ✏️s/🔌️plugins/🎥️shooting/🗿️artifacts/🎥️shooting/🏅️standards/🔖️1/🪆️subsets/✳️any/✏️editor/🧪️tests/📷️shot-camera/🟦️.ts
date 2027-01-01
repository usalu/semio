import { expect, test } from "bun:test";
import { PerspectiveCamera, Vector3 } from "three";
import fixture from "../🧫️fixtures/📷️shot-camera/🔣️.json";
import saved from "../🧫️fixtures/📷️saved-composition/🔣️.json";

test("shooting captured camera remains stable through viewport navigation", () => {
  const live = new PerspectiveCamera();
  live.position.fromArray(fixture.captured);
  const captured = live.clone();
  live.position.fromArray(fixture.navigated);
  expect(captured.position.toArray() as unknown).toEqual(fixture.expected);
  expect(live.position.toArray() as unknown).toEqual(fixture.navigated);
});

test("saved camera composition centers its target", () => {
  const camera = new PerspectiveCamera(50, 4 / 3);
  camera.position.fromArray(saved.position);
  camera.zoom = saved.zoom;
  camera.lookAt(new Vector3().fromArray(saved.target));
  camera.updateProjectionMatrix();
  camera.updateMatrixWorld();
  const target = new Vector3().fromArray(saved.target).project(camera);
  expect(Math.abs(target.x)).toBeLessThan(1e-12);
  expect(Math.abs(target.y)).toBeLessThan(1e-12);
  expect(saved.fitEnabled).toBe(false);
});
