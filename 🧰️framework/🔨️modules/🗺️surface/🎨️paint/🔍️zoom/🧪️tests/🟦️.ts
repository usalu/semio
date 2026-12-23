/** 🧪️ The shared zoom fixture against the TypeScript twin, with `d3-zoom`'s transform as an independent oracle. */
import { describe, expect, test } from "bun:test";
import { zoomIdentity, type ZoomTransform } from "d3-zoom";
import fixture from "../../🧪️tests/🧫️fixtures/🔍️zoom/🔣️.json";
import { CANVAS_CAMERA_ZOOM_MAX, CANVAS_CAMERA_ZOOM_MIN } from "../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { DRAG_THRESHOLD, dragZoom, pressZoom, rectBetween, releaseZoom, worldAt, ZOOM_MAX, ZOOM_MIN, ZOOM_STEP, zoomKey, type ZoomCamera, type ZoomLocale, type ZoomPoint, type ZoomRect } from "../🟦️.ts";

const viewport = { width: fixture.viewport[0]!, height: fixture.viewport[1]! };
const camera = ([x, y, zoom]: number[]): ZoomCamera => ({ x: x!, y: y!, zoom: zoom! });
const near = (actual: ZoomCamera, expected: number[]) => [actual.x, actual.y, actual.zoom].forEach((value, index) => expect(value).toBeCloseTo(expected[index]!, 9));
const transformOf = (at: ZoomCamera): ZoomTransform => zoomIdentity.translate(viewport.width / 2, viewport.height / 2).scale(at.zoom).translate(-at.x, -at.y);

describe("zoom tool", () => {
  test("shares the canvas camera limits", () => {
    expect([ZOOM_MIN, ZOOM_MAX]).toEqual([CANVAS_CAMERA_ZOOM_MIN, CANVAS_CAMERA_ZOOM_MAX]);
  });

  test("pointer gestures", () => {
    for (const row of fixture.gestures) {
      const before = camera(row.camera), press = row.press as unknown as ZoomPoint, release = row.release as unknown as ZoomPoint;
      let drag = pressZoom(press, row.alt);
      for (const move of row.moves) drag = dragZoom(drag, move as unknown as ZoomPoint);
      const after = releaseZoom(drag, before, viewport, release);
      near(after, row.expected);
      const finished = dragZoom(drag, release);
      if (!finished.dragged || row.alt) {
        const world = transformOf(before).invert([press[0], press[1]]);
        transformOf(after).apply(world).forEach((value, index) => expect(value).toBeCloseTo(press[index]!, 9));
        expect(after.zoom).toBeCloseTo(Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, before.zoom * (row.alt ? 1 / ZOOM_STEP : ZOOM_STEP))), 9);
      } else {
        const [x, y, width, height] = rectBetween(press, release);
        const center = transformOf(before).invert([x + width / 2, y + height / 2]);
        transformOf(after).apply(center).forEach((value, index) => expect(value).toBeCloseTo([viewport.width / 2, viewport.height / 2][index]!, 9));
        for (const corner of [[x, y], [x + width, y + height]] as [number, number][]) {
          const [sx, sy] = transformOf(after).apply(transformOf(before).invert(corner));
          expect(sx >= -1e-9 && sx <= viewport.width + 1e-9 && sy >= -1e-9 && sy <= viewport.height + 1e-9).toBe(true);
        }
        expect(Math.hypot(release[0] - press[0], release[1] - press[1])).toBeGreaterThanOrEqual(DRAG_THRESHOLD);
      }
    }
  });

  test("keyboard", () => {
    for (const row of fixture.keys) {
      let at = camera(row.camera), rect: ZoomRect | null = null;
      for (const step of row.steps as unknown as { key: string; shift: boolean; alt: boolean; locale: ZoomLocale; kind: string; rect: ZoomRect | null; text?: string; cameraAfter?: number[] }[]) {
        const result = zoomKey(rect, at, viewport, step.key, step, step.locale);
        expect({ name: row.name, kind: result.kind, rect: result.rect }).toEqual({ name: row.name, kind: step.kind, rect: step.rect });
        if (result.kind !== "ignored") expect(result.announcement).toBe(step.text!);
        if (result.kind === "camera") {
          near(result.camera, step.cameraAfter!);
          at = result.camera;
        }
        rect = result.rect;
      }
    }
  });

  test("world points agree with d3", () => {
    const at = camera([10, 20, 1.5]);
    worldAt(at, viewport, [33, 77]).forEach((value, index) => expect(value).toBeCloseTo(transformOf(at).invert([33, 77])[index]!, 9));
  });
});
