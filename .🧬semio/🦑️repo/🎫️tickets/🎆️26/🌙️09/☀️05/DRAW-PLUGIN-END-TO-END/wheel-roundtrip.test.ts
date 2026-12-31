import { expect, test } from "bun:test";
import { glMatrix, mat3, vec2 } from "gl-matrix";
glMatrix.setMatrixArrayType(Float64Array);
import { wheelCameraAtScreen } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧭️canvas2d-camera-gestures/🔣️.json" with { type: "json" };

test("reciprocal off-centre wheel turns", () => {
  const { initialCamera, anchor, zoomInDeltaY, zoomOutDeltaY, roundTripPairs, roundTripTolerance } = fixture.wheel;
  const { width, height } = fixture.surface;
  for (const deltas of [[zoomInDeltaY, zoomOutDeltaY], [zoomOutDeltaY, zoomInDeltaY]]) {
    let camera = initialCamera;
    for (let pair = 0; pair < roundTripPairs; pair++) for (const delta of deltas) camera = wheelCameraAtScreen(camera, anchor.x, anchor.y, delta, width, height);
    for (const key of ["x", "y", "zoom"] as const) expect(Math.abs(camera[key] - initialCamera[key])).toBeLessThan(roundTripTolerance);
  }
});

test("gl-matrix independently keeps the anchor and clamps zoom", () => {
  const { initialCamera, anchor, zoomInDeltaY, zoomOutDeltaY, zoomMinimum, zoomMaximum, roundTripTolerance } = fixture.wheel;
  const { width, height } = fixture.surface;
  const matrix = (camera: typeof initialCamera) => mat3.fromValues(camera.zoom, 0, 0, 0, camera.zoom, 0, width / 2 - camera.zoom * camera.x, height / 2 - camera.zoom * camera.y, 1);
  const inverse = mat3.invert(mat3.create(), matrix(initialCamera))!;
  const world = vec2.transformMat3(vec2.create(), [anchor.x, anchor.y], inverse);
  let camera = initialCamera;
  for (const delta of [zoomInDeltaY, zoomOutDeltaY, zoomOutDeltaY, zoomInDeltaY]) {
    camera = wheelCameraAtScreen(camera, anchor.x, anchor.y, delta, width, height);
    const screen = vec2.transformMat3(vec2.create(), world, matrix(camera));
    expect(Math.abs(screen[0]! - anchor.x)).toBeLessThan(roundTripTolerance);
    expect(Math.abs(screen[1]! - anchor.y)).toBeLessThan(roundTripTolerance);
  }
  expect(wheelCameraAtScreen({ ...initialCamera, zoom: zoomMinimum }, anchor.x, anchor.y, zoomOutDeltaY, width, height).zoom).toBe(zoomMinimum);
  expect(wheelCameraAtScreen({ ...initialCamera, zoom: zoomMaximum }, anchor.x, anchor.y, zoomInDeltaY, width, height).zoom).toBe(zoomMaximum);
});
