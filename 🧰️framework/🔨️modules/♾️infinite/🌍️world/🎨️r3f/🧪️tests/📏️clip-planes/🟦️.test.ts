/** 📏️ Small models stay inside the frustum, normal distances keep the CAD near plane, owned cameras are left alone. */
import { expect, test } from "bun:test";
import { Frustum, Matrix4, OrthographicCamera, PerspectiveCamera, Vector3 } from "three";
import { adaptiveOrbitCameraNear, setWorldCameraOwned, worldCameraOwned } from "../../📷️camera-view/📏️clip-planes/🟦️.ts";
import ownership from "./ownership.json";

test("a six centimetre model is visible from its framing distance", () => {
  const camera = new PerspectiveCamera(45, 1, adaptiveOrbitCameraNear(0.11), 524_288);
  camera.position.set(0, 0, 0.11);
  camera.updateMatrixWorld(true);
  const frustum = new Frustum().setFromProjectionMatrix(new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
  for (const z of [-0.04, 0, 0.04]) expect(frustum.containsPoint(new Vector3(0, 0, z))).toBe(true);
});

test("near stays positive and changes only at quantized orbit scales", () => {
  expect([0, 1, 4, 100, 1_000, 10_000, 100_000, 10_000_000].map(adaptiveOrbitCameraNear)).toEqual([0.01, 0.01, 0.01, 0.01, 0.01, 0.1, 1, 100]);
  expect(adaptiveOrbitCameraNear(Number.NaN)).toBe(0.01);
  for (const distance of [0.11, 4, 100_000, 10_000_000]) {
    const near = adaptiveOrbitCameraNear(distance);
    const camera = new PerspectiveCamera(45, 1, near, Math.max(524_288, distance * 1024));
    camera.position.z = distance;
    camera.updateMatrixWorld(true);
    const frustum = new Frustum().setFromProjectionMatrix(new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
    expect(frustum.containsPoint(new Vector3(0, 0, 0))).toBe(true);
    expect(frustum.containsPoint(new Vector3(0, 0, distance - near / 2))).toBe(false);
  }
});

test("ownership is explicit and independent of camera user data", () => {
  const camera = new PerspectiveCamera();
  camera.userData.world3dCameraOwned = true;
  expect(worldCameraOwned(camera)).toBe(false);
  setWorldCameraOwned(camera, "file-camera", true);
  expect(worldCameraOwned(camera)).toBe(true);
  setWorldCameraOwned(camera, "file-camera", false);
  expect(worldCameraOwned(camera)).toBe(false);
  expect(camera.userData.world3dCameraOwned).toBe(true);
});

test("projection transitions claim and release only their camera", () => {
  const first = new PerspectiveCamera();
  const second = new OrthographicCamera();
  first.userData.keep = "value";
  setWorldCameraOwned(first, "file-camera", true);
  expect([worldCameraOwned(first), worldCameraOwned(second)]).toEqual(ownership.claimed);
  setWorldCameraOwned(first, "file-camera", false);
  expect([worldCameraOwned(first), first.userData.keep]).toEqual(ownership.released);
});
