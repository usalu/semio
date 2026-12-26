/** 🚪️ The camera a node graph without a stored one opens on frames every node; a stored camera is left alone.
 * @see ../🟦️.ts */
import { describe, expect, it } from "vitest";
import type { NodeGraphNodeRecord } from "@semio-tech/framework";
import { followingGraphCameraV1, openingGraphCameraV1 } from "../🟦️.ts";

const node = (id: string, x: number, y: number) => ({ id, x, y, width: 160, height: 60, inputs: [], outputs: [] }) as unknown as NodeGraphNodeRecord;
const unset = { x: 0, y: 0, zoom: 1 };
const wide = [node("a", -600, 0), node("b", 600, 400)];

describe("🚪️ the opening camera of a node graph", () => {
  it("frames every node of a graph without a stored camera", () => {
    const camera = openingGraphCameraV1(unset, wide, 600, 400)!;
    for (const { x, y, width, height } of wide as unknown as { x: number; y: number; width: number; height: number }[]) {
      expect(Math.abs(x - camera.x) + width / 2).toBeLessThanOrEqual(300 / camera.zoom);
      expect(Math.abs(y - camera.y) + height / 2).toBeLessThanOrEqual(200 / camera.zoom);
    }
  });

  it("centres a small graph without enlarging it", () => {
    expect(openingGraphCameraV1(undefined, [node("a", 100, 50)], 600, 400)).toEqual({ x: 100, y: 50, zoom: 1 });
  });

  it("keeps a stored camera, an empty graph and a surface without a size", () => {
    expect(openingGraphCameraV1({ x: 5, y: 0, zoom: 1 }, wide, 600, 400)).toBeNull();
    expect(openingGraphCameraV1(unset, [], 600, 400)).toBeNull();
    expect(openingGraphCameraV1(unset, wide, 1, 1)).toBeNull();
  });
});

describe("🎥️ the view of a graph nobody moved", () => {
  const small = [node("a", 0, 0), node("b", 200, 100)];
  const framed = openingGraphCameraV1(unset, small, 600, 400)!;

  it("frames a graph again that grew out of sight", () => {
    expect(followingGraphCameraV1(framed, framed, [...small, node("c", 200, -400)], 600, 400)).toEqual(openingGraphCameraV1(unset, [...small, node("c", 200, -400)], 600, 400));
  });

  it("frames a graph again whose window became too small", () => {
    expect(followingGraphCameraV1(framed, framed, small, 600, 120)!.zoom).toBeLessThan(1);
  });

  it("rests while everything is visible", () => {
    expect(followingGraphCameraV1(framed, framed, [...small, node("c", 100, 0)], 600, 400)).toBeNull();
  });

  it("leaves a view alone that the user moved or that was never framed", () => {
    expect(followingGraphCameraV1(framed, { ...framed, x: framed.x + 40 }, [...small, node("c", 200, -400)], 600, 400)).toBeNull();
    expect(followingGraphCameraV1(null, framed, [...small, node("c", 200, -400)], 600, 400)).toBeNull();
  });
});
