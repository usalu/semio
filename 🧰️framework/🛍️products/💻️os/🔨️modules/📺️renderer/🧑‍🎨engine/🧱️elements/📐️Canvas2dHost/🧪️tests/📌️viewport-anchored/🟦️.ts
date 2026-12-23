import { describe, expect, it } from "vitest";
import { canvasContentBox, drawSceneNode, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";
import { canvasContentBoundsV1 } from "../../🧭️navigation/🟦️.ts";
import { hitLayerAt } from "../../🎯️local-select/🟦️.ts";
import type { CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";
import fixture from "./🔣️.json";

type Matrix = [number, number, number, number, number, number];

/** 🖊️ A context that keeps its transform stack and records where each text lands in device pixels. */
function recorder(camera: Matrix) {
  const stack: Matrix[] = [];
  let matrix = camera;
  const landed: [number, number][] = [];
  const target: Record<string, unknown> = {
    save: () => stack.push(matrix),
    restore: () => (matrix = stack.pop()!),
    setTransform: (...next: Matrix) => (matrix = next),
    fillText: (_: string, x: number, y: number) => landed.push([matrix[0] * x + matrix[2] * y + matrix[4], matrix[1] * x + matrix[3] * y + matrix[5]]),
  };
  const ctx = new Proxy(target, { get: (held, key) => (key in held ? held[key as string] : () => undefined), set: () => true });
  return { ctx: ctx as unknown as CanvasRenderingContext2D, landed };
}

describe("viewport-anchored layers", () => {
  const layer = fixture.layer as unknown as CanvasSceneNode;
  const ratio = fixture.pixelRatio;

  it.each(fixture.cameras)("stays at its screen position with the $name", ({ matrix }) => {
    const { ctx, landed } = recorder(matrix as Matrix);
    drawSceneNode(ctx, layer, new Map(), ratio);
    expect(landed).toEqual([[fixture.screen[0]! * ratio, fixture.screen[1]! * ratio]]);
    expect(landed[0]![0]).toBeLessThan(fixture.viewport[0]! * ratio);
    expect(landed[0]![1]).toBeLessThan(fixture.viewport[1]! * ratio);
  });

  it("leaves a page layer on the camera", () => {
    const { ctx, landed } = recorder(fixture.cameras[1]!.matrix as Matrix);
    drawSceneNode(ctx, { ...layer, viewportAnchored: false }, new Map(), ratio);
    expect(landed).not.toEqual([[fixture.screen[0]! * ratio, fixture.screen[1]! * ratio]]);
  });

  it("is no part of the content a framing measures", () => {
    const path = { id: "page", segments: [{ to: [0, 0] }, { to: [10, 10] }] } as unknown as CanvasSceneNode;
    expect(canvasContentBox([path, layer])).toEqual(canvasContentBox([path]));
  });

  it("is neither content to fit nor pickable", () => {
    const page = { id: "page", kind: "rect", x: 0, y: 0, width: 10, height: 10 } as unknown as CanvasLayerRecord;
    const mark = { id: "mark", kind: "circle", x: 100, y: 100, width: 8, height: 8, viewportAnchored: true } as unknown as CanvasLayerRecord;
    expect(canvasContentBoundsV1([page, mark])).toEqual(canvasContentBoundsV1([page]));
    expect(hitLayerAt([page, mark], [104, 104], 2)).toBeNull();
    expect(hitLayerAt([page, { ...mark, viewportAnchored: false }], [104, 104], 2)).toBe("mark");
  });
});
