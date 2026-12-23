/** 🎯️ Local selection preview: a press, a marquee or a lasso marks the layers it covers pending in the frame of the release, before the app answers.
 *   1. the hit test prefers a point layer to a line and honours the tolerance;
 *   2. the region test equals `d3-polygon` for point layers and a brute-force segment test for lines (enclosing keeps wholly-inside lines, crossing keeps touched ones);
 *   3. the session marks the pressed layer pending in the same call, keeps it while the app's selection overlay is unchanged, drops it when the overlay changes or its time-to-live ends. */
import { polygonContains } from "d3-polygon";
import { afterEach, describe, expect, it, vi } from "vitest";
import stack from "../../🎯️local-select/🧪️tests/🧫️fixtures/🗼️stack.json" with { type: "json" };
import type { CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";
import { hitLayerAt, hitLayersAt, layersInPolygon, pendingSelectionShapes, polygonHolds } from "../../🎯️local-select/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";

const node = (id: string, x: number, y: number): CanvasLayerRecord => ({ kind: "circle", id, x: x - 4, y: y - 4, width: 8, height: 8 });
const line = (id: string, x0: number, y0: number, x1: number, y1: number): CanvasLayerRecord => ({ kind: "line", id, x0, y0, x1, y1 });
const none = { shift: false, ctrl: false, meta: false, alt: false };

afterEach(() => vi.useRealTimers());

describe("the local hit test", () => {
  const layers = [line("el-a", 0, 0, 100, 0), node("node-a", 0, 0), node("node-b", 100, 0), { ...node("sel-node-a", 0, 0), overlay: true } as CanvasLayerRecord];

  it("prefers a point layer to a line, takes the nearest line otherwise and ignores overlays", () => {
    expect(hitLayerAt(layers, [1, 1], 6)).toBe("node-a");
    expect(hitLayerAt(layers, [50, 3], 6)).toBe("el-a");
    expect(hitLayerAt(layers, [50, 30], 6)).toBeNull();
    expect(hitLayerAt(layers, [103, 0], 6)).toBe("node-b");
  });

  it("lists every layer under the point once: points, then lines, then paths from the top down", () => {
    const area = (id: string): CanvasLayerRecord => ({ kind: "path", id, fill: "#000", segments: [{ kind: "move", to: [-10, -10] }, { kind: "line", to: [10, -10] }, { kind: "line", to: [10, 10] }, { kind: "line", to: [-10, 10] }, { kind: "close" }] }) as CanvasLayerRecord;
    expect(hitLayersAt([area("below"), area("above"), ...layers], [1, 1], 6)).toEqual(["node-a", "el-a", "above", "below"]);
    expect(hitLayersAt([area("below"), ...layers], [50, 30], 6)).toEqual([]);
  });

  it("lists every layer under the point once: points, then lines, then paths from the top down", () => {
    const area = (id: string): CanvasLayerRecord => ({ kind: "path", id, fill: "#000", segments: [{ kind: "move", to: [-10, -10] }, { kind: "line", to: [10, -10] }, { kind: "line", to: [10, 10] }, { kind: "line", to: [-10, 10] }, { kind: "close" }] }) as CanvasLayerRecord;
    expect(hitLayersAt([area("below"), area("above"), ...layers], [1, 1], 6)).toEqual(["node-a", "el-a", "above", "below"]);
    expect(hitLayersAt([area("below"), ...layers], [50, 30], 6)).toEqual([]);
  });
});

describe("the local region test", () => {
  const square: readonly (readonly [number, number])[] = [[0, 0], [100, 0], [100, 100], [0, 100]];

  it("agrees with d3-polygon on point layers", () => {
    let seed = 7;
    const random = () => ((seed = (seed * 16807) % 2147483647) / 2147483647) * 160 - 30;
    const polygon: readonly (readonly [number, number])[] = [[10, 5], [90, 20], [70, 95], [30, 80], [5, 40]];
    const nodes = Array.from({ length: 200 }, (_, index) => node(`n${index}`, random(), random()));
    const mine = new Set(layersInPolygon(nodes, polygon, true));
    for (const layer of nodes) expect(mine.has(layer.id!), layer.id).toBe(polygonContains(polygon as [number, number][], [layer.x! + 4, layer.y! + 4]));
    expect([0, 1, 2, 3].every((index) => polygonHolds(square, [index * 20 + 10, 50]) === polygonContains(square as [number, number][], [index * 20 + 10, 50]))).toBe(true);
  });

  it("keeps a line wholly inside when enclosing and any line the region touches when crossing", () => {
    const lines = [line("inside", 10, 10, 90, 90), line("cutting", -50, 50, 50, 50), line("outside", 200, 200, 300, 300), line("through", -50, -50, 150, 150)];
    expect(layersInPolygon(lines, square, true)).toEqual(["inside"]);
    expect(layersInPolygon(lines, square, false)).toEqual(["inside", "cutting", "through"]);
    expect(layersInPolygon(lines, [[0, 0], [1, 1]], false)).toEqual([]);
  });

  it("turns ids into a ring for a point layer and a stroke for a line", () => {
    const shapes = pendingSelectionShapes([node("a", 5, 5), line("b", 0, 0, 1, 1)], ["a", "b", "missing"]);
    expect(shapes.map((shape) => shape.kind)).toEqual(["ring", "stroke"]);
  });
});

describe("the session's pending selection", () => {
  const scene = (overlayIds: readonly string[]) => JSON.stringify([{ id: "meta:utility", role: "meta", utility: "selectDirect", localSelect: true }, node("node-a", 10, 10), line("el-a", 10, 10, 90, 10), ...overlayIds.map((id) => ({ ...node(id, 10, 10), overlay: true }))]);
  const mounted = (json: () => string) => {
    const live = new JsonLayersCanvasSession(json, { x: 0, y: 0, zoom: 1 }, () => undefined, () => Promise.resolve());
    live.setSize(640, 480, 1);
    (live as any).localSelect = true;
    return live;
  };

  it("marks the pressed node pending in the same call and drops it when the selection overlay changes", () => {
    let json = scene([]);
    const live = mounted(() => json);
    live.pointerDown(330, 250, 0, false, { ...none, shift: true });
    expect((live as any).pending.shapes).toHaveLength(1);
    live.syncLayersJson();
    expect((live as any).pending).not.toBeNull();
    json = scene(["sel-node-node-a"]);
    live.syncLayersJson();
    expect((live as any).pending).toBeNull();
    live.pointerUp(330, 250, { ...none, shift: true });
  });

  it("drops a pending selection the app never answers after its time-to-live, and marks nothing on empty canvas", () => {
    vi.useFakeTimers();
    const live = mounted(() => scene([]));
    live.pointerDown(330, 250, 0, false, { ...none, shift: true });
    expect((live as any).pending).not.toBeNull();
    vi.advanceTimersByTime(1600);
    expect((live as any).pending).toBeNull();
    live.pointerUp(330, 250, { ...none, shift: true });
    live.pointerDown(600, 450, 0, false, { ...none, shift: true });
    expect((live as any).pending).toBeNull();
  });

  it("marks a marquee's covered layers when the drag is released", () => {
    const live = mounted(() => scene([]));
    (live as any).localDrag = "rectangle";
    live.pointerDown(300, 220, 0, false, none);
    live.pointerMove(420, 300, none);
    live.pointerUp(420, 300, none);
    expect((live as any).pending.shapes.map((shape: { kind: string }) => shape.kind).sort()).toEqual(["ring", "stroke"]);
  });
});

describe("layers stacked under one point", () => {
  const layers = stack.layers as unknown as readonly CanvasLayerRecord[];
  it.each(stack.probes)("lists what a click takes first, then what it covers, at $at", ({ at, hits }) => {
    expect(hitLayersAt(layers, at as [number, number], stack.tolerance)).toEqual(hits);
    const filled = stack.layers.filter((layer) => layer.segments && polygonContains(layer.segments.flatMap((segment) => ("to" in segment ? [segment.to as [number, number]] : [])), at as [number, number])).map((layer) => layer.id);
    expect(hits.filter((id) => id !== "rule")).toEqual(filled.reverse());
  });
});
