import { expect, test } from "bun:test";
import { PerspectiveCamera } from "three";
import { setWorldCameraOwned, worldCameraOwned } from "../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts";

test("file ownership and transition ownership remain independent", () => {
  const first = new PerspectiveCamera(), second = new PerspectiveCamera();
  first.userData.world3dCameraOwned = true;
  expect([worldCameraOwned(first), worldCameraOwned(second)]).toEqual([true, false]);
  setWorldCameraOwned(first, true);
  setWorldCameraOwned(first, false);
  expect(worldCameraOwned(first)).toBe(true);
  delete first.userData.world3dCameraOwned;
  expect(worldCameraOwned(first)).toBe(false);
  setWorldCameraOwned(second, true);
  expect([worldCameraOwned(first), worldCameraOwned(second)]).toEqual([false, true]);
  setWorldCameraOwned(second, false);
  expect(worldCameraOwned(second)).toBe(false);
});
