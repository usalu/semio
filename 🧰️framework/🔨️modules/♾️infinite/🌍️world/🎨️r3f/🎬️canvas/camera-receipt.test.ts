import { expect, test } from "bun:test";
import { OrthographicCamera, PerspectiveCamera } from "three";
import fixture from "./camera-receipt.json" with { type: "json" };
import { worldCameraReceiptZoomV1 } from "./camera-receipt.ts";

test("camera receipt follows Three's live orthographic zoom and preserves perspective zoom", () => {
  for (const row of fixture.cases) {
    const camera = row.projection === "orthographic" ? new OrthographicCamera(-1, 1, 1, -1) : new PerspectiveCamera();
    camera.zoom = row.liveZoom;
    camera.updateProjectionMatrix();
    expect(worldCameraReceiptZoomV1(camera, row.authoredZoom)).toBe(row.expectedZoom);
  }
  expect(worldCameraReceiptZoomV1({ isOrthographicCamera: true, zoom: 3 } as never, 1)).toBe(3);
});
