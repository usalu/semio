import { describe, expect, test } from "bun:test";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import { CAMERA_SYNC_DEBOUNCE_MS } from "../../🟢️shared/🟦️.tsx";

const session = () => {
  const changes: string[] = [];
  const s = new JsonLayersCanvasSession(() => "[]", { x: 0, y: 0, zoom: 1 }, (_camera, origin) => changes.push(origin));
  let paints = 0;
  s.renderFrame = () => { paints += 1; };
  s.setSize(800, 600, 1);
  paints = 0;
  return { s, changes, paints: () => paints };
};

describe("camera input paints", () => {
  test("a wheel step moves the camera and leaves the paint to the canvas owner", () => {
    const { s, changes, paints } = session();
    for (let step = 0; step < 5; step += 1) s.wheel(400, 300, -100);
    expect(changes).toEqual(Array(5).fill("gesture"));
    expect(paints()).toBe(0);
  });

  test("a middle-button pan moves the camera and leaves the paint to the canvas owner", () => {
    const { s, changes, paints } = session();
    s.pointerDown(100, 100, 1, false);
    for (let step = 1; step <= 5; step += 1) s.pointerMove(100 + step * 10, 100);
    s.pointerUp(150, 100);
    expect(changes).toHaveLength(5);
    expect(paints()).toBe(0);
  });

  test("a pinch step moves the camera and leaves the paint to the canvas owner", () => {
    const { s, paints } = session();
    s.pinch({ scale: 1.1, centerX: 400, centerY: 300, panX: 4, panY: 2 } as never);
    expect(paints()).toBe(0);
  });

  test("the camera commit waits out a pause, not the gap between two inputs of one gesture", () => {
    expect(CAMERA_SYNC_DEBOUNCE_MS).toBeGreaterThanOrEqual(500);
  });
});
