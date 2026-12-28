/** 🧪️ The turned camera against the shared cases, Three.js and, upright, the plain canvas camera. */
import { describe, expect, test } from "bun:test";
import { Matrix3, OrthographicCamera, Vector3 } from "three";
import { pinchMotion, pinchStart, pinchViewMove, ROTATION_DEAD_ZONE, type PinchPoint } from "../../../../../🕹️interaction/👆️gesture/🤏️motion/🟦️.ts";
import { fitCanvasFrame } from "../../../../../🖱️ui/🎬️scene/📷️framing/🟦️.ts";
import { screenToWorldLogical, wheelCameraAtScreen, worldToScreenLogical, zoomCameraAtScreen } from "../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";
import { applyGesture, fitRotated, inverseViewMatrix, normaliseRotation, resetRotation, rotateViewAbout, rotatedPinch, rotatedScreenToWorld, rotatedViewQuad, rotatedVisibleBounds, rotatedWheelAt, rotatedWorldToScreen, rotatedZoomAt, snapRotation, viewMatrix, type RotatedCamera, type ViewMatrix, type ViewPoint } from "../../🟦️.ts";

const near = (actual: unknown, expected: unknown, digits = 6): void => {
  if (typeof expected === "number") expect(actual as number).toBeCloseTo(expected, digits);
  else for (const [key, value] of Object.entries(expected as object)) near((actual as Record<string, unknown>)[key], value, digits);
};
const three = (camera: RotatedCamera, [width, height]: ViewPoint, [x, y]: ViewPoint): [number, number] => {
  const view = new OrthographicCamera(-width / 2, width / 2, -height / 2, height / 2, 0.1, 100);
  view.position.set(camera.x, camera.y, 10);
  view.zoom = camera.zoom;
  view.rotation.z = (-camera.rotation * Math.PI) / 180;
  view.updateProjectionMatrix();
  view.updateMatrixWorld(true);
  const projected = new Vector3(x, y, 0).project(view);
  return [((projected.x + 1) / 2) * width, ((1 - projected.y) / 2) * height];
};

const after = ([a, b, c, d, e, f]: ViewMatrix, [g, h, i, j, k, l]: ViewMatrix): number[] => {
  const [m, n, , o, p, , q, r] = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1).multiply(new Matrix3().set(g, i, k, h, j, l, 0, 0, 1)).elements;
  return [m!, n!, o!, p!, q!, r!];
};

describe("rotated camera", () => {
  test("screens, view matrix, inverse and visible bounds", () => {
    for (const row of fixture.views) {
      const size = row.size as unknown as ViewPoint;
      near(viewMatrix(row.camera, size), row.matrix);
      near(rotatedViewQuad(row.camera, size), row.quad);
      near(rotatedVisibleBounds(row.camera, size), row.bounds);
      row.points.forEach((point, at) => {
        const screen = rotatedWorldToScreen(row.camera, size, point as unknown as ViewPoint);
        near(screen, row.screens[at]);
        near(screen, three(row.camera, size, point as unknown as ViewPoint));
        near(rotatedScreenToWorld(row.camera, size, screen), point);
      });
      near(after(viewMatrix(row.camera, size), inverseViewMatrix(row.camera, size)), [1, 0, 0, 1, 0, 0]);
    }
  });
  test("zoom, wheel, pinch and turning about a point", () => {
    for (const row of fixture.anchored as any[]) {
      const next = row.op === "zoom" ? rotatedZoomAt(row.camera, row.size, row.anchor, row.zoom) : row.op === "wheel" ? rotatedWheelAt(row.camera, row.size, row.anchor, row.deltaY) : row.op === "rotate" ? rotateViewAbout(row.camera, row.size, row.anchor, row.rotation) : rotatedPinch(row.camera, row.size, row.scale, row.centroid, row.pan, row.turn);
      near(next, row.expected);
    }
  });
  test("gesture moves, also at the zoom limits and along a chain", () => {
    for (const row of fixture.gestures as any[]) {
      const next = applyGesture(row.camera, row.size, row)!;
      near(next, row.expected);
      near(rotatedWorldToScreen(next, row.size, rotatedScreenToWorld(row.camera, row.size, row.from)), row.to);
      if (!row.clamped) near(viewMatrix(next, row.size), after(row.matrix as ViewMatrix, viewMatrix(row.camera, row.size)));
    }
    const { chain } = fixture as any;
    const stepped = chain.steps.reduce((camera: RotatedCamera, step: any) => applyGesture(camera, chain.size, step)!, chain.camera);
    near(stepped, chain.expected);
    near(applyGesture(chain.camera, chain.size, { matrix: chain.total, from: chain.from, to: chain.to }), stepped);
  });
  test("takes the view moves of the two-finger module as they are", () => {
    const size = [800, 600] as const, start = fixture.views[1]!.camera;
    const from = [[300, 300], [500, 300]] as const;
    let motion = pinchStart(from), camera: RotatedCamera = start;
    for (const to of [[[310, 290], [520, 310]], [[280, 250], [560, 380]], [[350, 200], [420, 430]]] as const satisfies readonly (readonly [PinchPoint, PinchPoint])[]) {
      const next = pinchMotion(from, to, motion, ROTATION_DEAD_ZONE);
      camera = applyGesture(camera, size, pinchViewMove(motion, next))!;
      motion = next;
      near(viewMatrix(camera, size), after([...motion.matrix], viewMatrix(start, size)));
    }
  });
  test("an unusable zoom counts as 1", () => {
    const size = [800, 600] as const, whole = { x: 10, y: -20, zoom: 1, rotation: 30 };
    for (const zoom of [...fixture.unusableZooms, Number.NaN, Number.POSITIVE_INFINITY]) {
      const broken = { ...whole, zoom };
      expect(viewMatrix(broken, size)).toEqual(viewMatrix(whole, size));
      expect(inverseViewMatrix(broken, size)).toEqual(inverseViewMatrix(whole, size));
      expect(rotatedWorldToScreen(broken, size, [3, 4])).toEqual(rotatedWorldToScreen(whole, size, [3, 4]));
      expect(rotatedWheelAt(broken, size, [100, 50], -1)).toEqual(rotatedWheelAt(whole, size, [100, 50], -1));
      expect(rotateViewAbout(broken, size, [100, 50], 45)).toEqual(rotateViewAbout(whole, size, [100, 50], 45));
      const step = { matrix: [2, 0, 0, 2, 0, 0], from: [1, 2], to: [2, 4] } as const;
      expect(applyGesture(broken, size, step)).toEqual(applyGesture(whole, size, step));
    }
  });
  test("refused matrices", () => {
    for (const row of fixture.refused as any[]) expect(applyGesture(fixture.views[1]!.camera, [800, 600], { matrix: row.matrix.map((value: number | null) => value ?? Number.NaN), from: [1, 2], to: [3, 4] })).toBeNull();
  });
  test("normalise, snap, reset and fit", () => {
    for (const row of fixture.turns) {
      expect(normaliseRotation(row.value)).toBeCloseTo(row.normalised, 9);
      expect(snapRotation(row.value)).toBe(row.snapped);
    }
    expect(resetRotation(fixture.views[1]!.camera)).toEqual({ ...fixture.views[1]!.camera, rotation: 0 });
    for (const row of fixture.fits as any[]) near(fitRotated(row.bounds, row.size, row.padding, row.insets, row.rotation), row.expected);
    expect(fitRotated([1, 0, 0, 1], [800, 600], 0, [0, 0, 0, 0], 0)).toBeNull();
  });
  test("upright it is exactly the plain camera", () => {
    for (let at = 0; at < 200; at++) {
      const camera = { x: (at * 37.91) % 1013 - 500, y: (at * 91.73) % 787 - 390, zoom: 0.05 + ((at * 0.3137) % 31), rotation: 0 };
      const size = [801 + at, 599.5] as const, point = [at * 3.3 - 100, 250 - at * 1.7] as const;
      const plain = worldToScreenLogical(point[0], point[1], camera, size[0], size[1]);
      expect(rotatedWorldToScreen(camera, size, point)).toEqual([plain.x, plain.y]);
      const back = screenToWorldLogical(point[0], point[1], camera, size[0], size[1]);
      expect(rotatedScreenToWorld(camera, size, point)).toEqual([back.x, back.y]);
      expect(rotatedWheelAt(camera, size, point, -1)).toEqual({ ...wheelCameraAtScreen(camera, point[0], point[1], -1, size[0], size[1]), rotation: 0 });
      expect(rotatedZoomAt(camera, size, point, camera.zoom * 1.7)).toEqual({ ...zoomCameraAtScreen(camera, point[0], point[1], 1.7, size[0], size[1]), rotation: 0 });
      const bounds = [point[0], point[1], point[0] + 300 + at, point[1] + 120] as const, insets = [40, 0, 10, 60] as const;
      expect(fitRotated(bounds, size, 48, insets, 0)).toEqual({ ...fitCanvasFrame({ revision: 0, bounds, padding: 48 }, size[0], size[1], { top: 40, right: 0, bottom: 10, left: 60 })!, rotation: 0 });
    }
  });
});
