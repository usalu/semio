import { expect, test } from "bun:test";
import { Camera, OrthographicCamera, PerspectiveCamera } from "three";
import { worldCameraReceiptZoomV1 } from "../../🎬️canvas/camera-receipt.ts";

test("receipts use live perspective and orthographic zoom", () => {
  for (const camera of [new PerspectiveCamera(), new OrthographicCamera()]) {
    camera.zoom = 3;
    expect(worldCameraReceiptZoomV1(camera, 7)).toBe(camera.zoom);
  }
});

test("a non-zoomable camera keeps the supplied zoom", () => {
  const camera = new Camera();
  expect(worldCameraReceiptZoomV1(camera, 7)).toBe(7);
  expect(worldCameraReceiptZoomV1(camera)).toBe(1);
});

test("receipts accept cameras from another Three installation", () => {
  expect(worldCameraReceiptZoomV1({ isOrthographicCamera: true, zoom: 4 }, 7)).toBe(4);
});
