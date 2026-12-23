/** 🧪️ The rotated view against its fixture, against the `gl-matrix` transform of the same pan, zoom and turn, and against the
 * unrotated canvas camera at zero degrees. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mat2d, vec2 } from "gl-matrix";

import { anchoredView, contentAffine, documentToScreen, fitView, hitsPoint, hitsRect, panView, screenBounds, screenToDocument, visibleBounds, type RotatedCamera, type ViewPoint } from "../🟦️.ts";
import { screenToWorldLogical } from "../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const viewport = fixture.viewport as unknown as ViewPoint;
const close = (actual: ArrayLike<number>, expected: ArrayLike<number>, digits = 9) => Array.from(expected).forEach((value, at) => expect(actual[at]!).toBeCloseTo(value, digits));
const oracle = (camera: RotatedCamera) => {
  const matrix = mat2d.fromTranslation(mat2d.create(), [viewport[0] / 2, viewport[1] / 2]);
  mat2d.scale(matrix, matrix, [camera.zoom, camera.zoom]);
  mat2d.rotate(matrix, matrix, (camera.degrees * Math.PI) / 180);
  return mat2d.translate(matrix, matrix, [-camera.x, -camera.y]);
};
const cameras: RotatedCamera[] = [0, 17, 90, 133.5, 180, 271, 359].flatMap(degrees => [0.05, 1, 7.5].map(zoom => ({ x: 312, y: -88, zoom, degrees })));
const probes: ViewPoint[] = [[0, 0], [800, 600], [-40, 913], [401.5, 299.25]];

test("the fixture points map both ways and every camera is valid", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const item of fixture.points) {
    expect(validate(item.camera)).toBe(true);
    close(documentToScreen(item.camera, viewport, item.document as unknown as ViewPoint), item.screen);
    close(screenToDocument(item.camera, viewport, item.screen as unknown as ViewPoint), item.document);
  }
});

test("affine and both directions agree with gl-matrix and never mirror", () => {
  for (const camera of cameras) {
    const matrix = oracle(camera), inverse = mat2d.invert(mat2d.create(), matrix)!, affine = contentAffine(camera, viewport);
    close(affine, matrix, 2);
    expect(affine[0] * affine[3] - affine[1] * affine[2]).toBeCloseTo(camera.zoom ** 2, 9);
    for (const probe of probes) {
      close(documentToScreen(camera, viewport, probe), vec2.transformMat2d(vec2.create(), probe as [number, number], matrix), 1);
      close(screenToDocument(camera, viewport, probe), vec2.transformMat2d(vec2.create(), probe as [number, number], inverse), 1);
    }
  }
});

test("without a turn it is the canvas camera", () => {
  for (const camera of cameras.filter(camera => camera.degrees === 0))
    for (const probe of probes) {
      const world = screenToWorldLogical(probe[0], probe[1], camera, viewport[0], viewport[1]);
      close(screenToDocument(camera, viewport, probe), [world.x, world.y]);
    }
});

test("visible and screen bounds hold every corner", () => {
  for (const item of fixture.visible) {
    const bounds = visibleBounds(item.camera, viewport);
    close([bounds.x, bounds.y, bounds.width, bounds.height], item.bounds);
  }
  for (const camera of cameras) {
    const all = screenBounds(camera, viewport, visibleBounds(camera, viewport));
    expect(all.x).toBeLessThanOrEqual(1e-6);
    expect(all.y).toBeLessThanOrEqual(1e-6);
    expect(all.x + all.width).toBeGreaterThanOrEqual(viewport[0] - 1e-6);
    expect(all.y + all.height).toBeGreaterThanOrEqual(viewport[1] - 1e-6);
  }
});

test("hit tests follow the turned content", () => {
  const camera = { x: 100, y: 50, zoom: 2, degrees: 90 }, rect = { x: 105, y: 65, width: 10, height: 10 };
  expect(hitsRect(camera, viewport, [360, 320], rect)).toBe(true);
  expect(hitsRect(camera, viewport, [420, 340], rect)).toBe(false);
  expect(hitsPoint(camera, viewport, [363, 324], [110, 70], 5)).toBe(true);
  expect(hitsPoint(camera, viewport, [364, 324], [110, 70], 5)).toBe(false);
});

test("panning drags the content and an anchored zoom or turn keeps the point under the pointer", () => {
  for (const camera of cameras) {
    const held: ViewPoint = [123, 456], document = screenToDocument(camera, viewport, held);
    close(documentToScreen(panView(camera, viewport, [30, -12]), viewport, document), [153, 444], 6);
    const next = anchoredView(camera, viewport, held, camera.zoom * 1.1, camera.degrees + 15);
    close(documentToScreen(next, viewport, document), held, 6);
    expect(next.degrees).toBeCloseTo((camera.degrees + 15) % 360, 9);
  }
});

test("fitting frames the turned content", () => {
  for (const item of fixture.fit) {
    const [x, y, width, height] = item.content as [number, number, number, number];
    const camera = fitView({ x, y, width, height }, viewport, item.padding, item.degrees, item.limits as unknown as ViewPoint);
    close([camera.x, camera.y, camera.zoom, camera.degrees], [item.camera.x, item.camera.y, item.camera.zoom, item.camera.degrees]);
  }
});
