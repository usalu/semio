/** 🖊️ SVG path geometry reaches the platform Path2D without flattening arcs. */
import { afterEach, expect, it, vi } from "vitest";
import { SVGLoader } from "three/examples/jsm/loaders/SVGLoader.js";
import frames from "./repaint.json";
import { drawSceneNode, buildScenePath } from "../../🎨️paint/🟦️.ts";
import fixture from "../🧫️fixtures/🖊️path/🔣️.json";

class PathCapture {
  readonly svg?: string;
  constructor(svg?: string) {this.svg=svg;}
  moveTo() {}
  lineTo() {}
  quadraticCurveTo() {}
  bezierCurveTo() {}
  closePath() {}
}

afterEach(() => vi.unstubAllGlobals());

for (const testCase of fixture.cases) it(`preserves ${testCase.id}`, () => {
  vi.stubGlobal("Path2D", PathCapture);
  const result = buildScenePath(testCase.segments as Parameters<typeof buildScenePath>[0]) as unknown as PathCapture;
  expect(result.svg).toBe(testCase.svg);
});

it("preserves the circular midpoint through the independent Three.js SVG parser", () => {
  vi.stubGlobal("Path2D", PathCapture);
  const result = buildScenePath(fixture.cases[0]!.segments as Parameters<typeof buildScenePath>[0]) as unknown as PathCapture;
  const oracle = new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${result.svg}"/></svg>`);
  const midpoint = oracle.paths[0]!.subPaths[0]!.getPoint(0.5);
  expect(midpoint.x).toBeCloseTo(Math.sqrt(50), 12);
  expect(midpoint.y).toBeCloseTo(Math.sqrt(50), 12);
});

it("shares an immutable scene path between a clip and its paint across redraws", () => {
  vi.stubGlobal("Path2D", PathCapture);
  const seen = new Set<PathCapture>();
  const context = { save() {}, restore() {}, transform: vi.fn(), fill: vi.fn(), clip: vi.fn() };
  for (const frame of frames) {
    const source = fixture.cases[frame.geometry]!;
    const segments = source.segments as PathSegment[];
    const transform = [1, 0, 0, 1, frame.offset, 0];
    drawSceneNode(context as unknown as CanvasRenderingContext2D, {
      segments, transform, clipPaths: [{ segments }], opacity: frame.opacity, fill: { kind: "solid", color: [1, 0, 0, 1] },
    }, new Map());
    const path = context.fill.mock.lastCall![0] as PathCapture;
    seen.add(path);
    expect(context.transform.mock.lastCall).toEqual(transform);
    expect(context.clip.mock.lastCall![0]).toBe(path);
    expect(seen.size).toBe(frame.paths);
    const parse = (d: string) => new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${d}"/></svg>`).paths[0]!.subPaths[0]!.getPoints(8);
    expect(parse(path.svg!)).toEqual(parse(source.svg));
    expect(buildScenePath(segments)).not.toBe(path);
  }
});

it("does not construct a path for an empty scene", () => {
  vi.stubGlobal("Path2D", PathCapture);
  expect(buildScenePath([])).toBeNull();
  expect(buildScenePath(undefined)).toBeNull();
});

import { paintDrawingScene, type PathSegment } from "@semio-tech/framework/2d";

it("preserves arcs in raster paint and clipping", () => {
  vi.stubGlobal("Path2D", PathCapture);
  const context = {
    clearRect: vi.fn(), save: vi.fn(), restore: vi.fn(), transform: vi.fn(), beginPath: vi.fn(),
    moveTo: vi.fn(), lineTo: vi.fn(), clip: vi.fn(), fill: vi.fn(), stroke: vi.fn(), setLineDash: vi.fn(),
  };
  const segments = fixture.cases[0]!.segments as PathSegment[];
  paintDrawingScene(context as unknown as CanvasRenderingContext2D, {width: 20, height: 20, nodes: [{
    transform: [1, 0, 0, 1, 0, 0], node: {kind: "path", segments}, clip: segments,
    fill: {kind: "solid", color: [1, 0, 0, 1]}, stroke: {color: [0, 0, 0, 1], width: 1, cap: "butt", join: "miter"},
  }]});
  for (const call of [context.clip, context.fill, context.stroke]) expect(call).toHaveBeenCalledWith(expect.objectContaining({svg: fixture.cases[0]!.svg}));
});
