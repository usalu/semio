/** 🎨️ Authored stroke geometry scales with the artwork and disabled paint stays invisible. */
import { afterEach, expect, it, vi } from "vitest";
import { Vector2 } from "three";
import { SVGLoader } from "three/examples/jsm/loaders/SVGLoader.js";
import { drawSceneNode } from "../../🎨️paint/🟦️.ts";
import Ajv2020 from "ajv";
import {JSDOM} from "jsdom";
import { wgpuTextCatalogFixture as catalogFixture, wgpuTextCatalogSchema as catalogSchema } from "@semio-tech/ui/testing/fixtures";
import patternOpacity from "../../../🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🧱️pattern-paint/🧪️tests/opacity.json";
import fixture from "../🧫️fixtures/🎨️paint/🔣️.json";
import pendingOpacity from "../🧫️fixtures/🎨️paint/🧱️pending-opacity.json";
import pdfOrientedFormFixture from "../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️oriented-form-clip.json";
import pdfPathClipFixture from "../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️path-clips.json";
import pdfTextFixture from "../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️text-paint.json";
import { paintDrawingScene, type PathSegment, type StrokeStyle } from "@semio-tech/framework/2d";

function context() {
  vi.stubGlobal("Path2D", class { readonly svg?: string;constructor(svg?: string) {this.svg=svg;} });
  return {clearRect: vi.fn(), save: vi.fn(), restore: vi.fn(), transform: vi.fn(), fill: vi.fn(), stroke: vi.fn(), setLineDash: vi.fn(), lineWidth: 0};
}

afterEach(() => vi.unstubAllGlobals());

it("selects each explicit first-party catalog family with valid CSS font syntax",()=>{
  expect(new Ajv2020({strict:true}).compile(catalogSchema)(catalogFixture)).toBe(true);
  const dom=new JSDOM("<span></span>");const style=dom.window.document.querySelector("span")!.style;
  for(const row of catalogFixture.families){
    const ctx={...context(),font:"",fillText:vi.fn()};
    const fontFamily=row.name as NonNullable<Parameters<typeof drawSceneNode>[1]["text"]>["fontFamily"];
    drawSceneNode(ctx as unknown as CanvasRenderingContext2D,{text:{content:row.character,size:catalogFixture.size,fontFamily},fill:{kind:"solid",color:[0,0,0,1]}},new Map());
    style.font=ctx.font;expect(style.fontSize).toBe(`${catalogFixture.size}px`);expect(style.fontFamily.replaceAll('"',"")).toBe(row.name);expect(ctx.fillText).toHaveBeenCalledTimes(1);
  }
  dom.window.close();
});

for (const example of fixture.zoomCases) it(`scales the authored stroke at zoom ${example.zoom}`, () => {
  const ctx = context();
  const layer = {segments: fixture.segments, stroke: fixture.stroke} as Parameters<typeof drawSceneNode>[1];
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, layer, new Map());
  const oracle = SVGLoader.pointsToStroke([new Vector2(0, 0), new Vector2(10, 0)], SVGLoader.getStrokeStyle(fixture.stroke.width, "#000", fixture.stroke.join, fixture.stroke.cap))!;
  oracle.computeBoundingBox();
  const width = oracle.boundingBox!.max.y - oracle.boundingBox!.min.y;
  expect(ctx.lineWidth).toBeCloseTo(width, 12);
  expect(ctx.lineWidth * example.zoom).toBeCloseTo(example.screenWidth, 12);
  expect(ctx.setLineDash).toHaveBeenCalledWith(fixture.stroke.dash);
  expect(ctx.stroke).toHaveBeenCalledTimes(1);
  oracle.dispose();
});

for (const example of fixture.screenSpace.cases) it(`keeps the screen-space stroke ${example.screenWidth} px wide at zoom ${example.zoom} and pixel ratio ${example.pixelRatio}`, () => {
  const scale = example.zoom * example.pixelRatio;
  const ctx = {...context(), getTransform: () => ({a: scale, b: 0, c: 0, d: scale})};
  const layer = {segments: fixture.segments, stroke: fixture.screenSpace.stroke} as Parameters<typeof drawSceneNode>[1];
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, layer, new Map(), example.pixelRatio);
  const oracle = SVGLoader.pointsToStroke([new Vector2(0, 0), new Vector2(10, 0)], SVGLoader.getStrokeStyle(ctx.lineWidth, "#000", fixture.screenSpace.stroke.join, fixture.screenSpace.stroke.cap))!;
  oracle.computeBoundingBox();
  expect((oracle.boundingBox!.max.y - oracle.boundingBox!.min.y) * example.zoom).toBeCloseTo(example.screenWidth, 12);
  expect(ctx.lineWidth * example.zoom).toBeCloseTo(example.screenWidth, 12);
  expect(ctx.setLineDash).toHaveBeenCalledWith(fixture.screenSpace.stroke.dash.map((length) => length / example.zoom));
  oracle.dispose();
});

it("scales a stroke without the screen-space flag with the camera", () => {
  const ctx = {...context(), getTransform: () => ({a: 8, b: 0, c: 0, d: 8})};
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, {segments: fixture.segments, stroke: {...fixture.screenSpace.stroke, screenSpace: false}} as Parameters<typeof drawSceneNode>[1], new Map());
  expect(ctx.lineWidth).toBe(fixture.screenSpace.stroke.width);
});

for (const example of fixture.unpainted) it(`leaves ${example.id} invisible`, () => {
  const ctx = context();
  const layer = {segments: fixture.segments, ...example} as Parameters<typeof drawSceneNode>[1];
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, layer, new Map());
  expect(ctx.fill).not.toHaveBeenCalled();
  expect(ctx.stroke).not.toHaveBeenCalled();
  const raster = context();
  paintDrawingScene(raster as unknown as CanvasRenderingContext2D, {width: 20, height: 20, nodes: [{
    transform: [1, 0, 0, 1, 0, 0], node: {kind: "path", segments: fixture.segments as PathSegment[]},
    stroke: example.stroke as StrokeStyle | undefined,
  }]});
  expect(raster.fill).not.toHaveBeenCalled();
  expect(raster.stroke).not.toHaveBeenCalled();
});

import textFixture from "../🧫️fixtures/📝️text/🔣️.json";

it("paints authored line breaks at separate baselines", () => {
  const ctx = {...context(), fillText: vi.fn()};
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, {x: textFixture.x, y: textFixture.y, text: {...textFixture,fontFamily:"Anta"}, fill: {kind: "solid", color: [0, 0, 0, 1]}}, new Map());
  expect(ctx.fillText.mock.calls).toEqual(textFixture.lines.flatMap((line, index) => line ? [[line, textFixture.x, textFixture.baselines[index]]] : []));
});

it("respects disabled fill and authored text stroke", () => {
  const ctx = {...context(), fillText: vi.fn(), strokeText: vi.fn()};
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, {text: {content: "Outline", size: 10,fontFamily:"Anta"}, stroke: {color: [1, 0, 0, 1], width: 2}}, new Map());
  expect(ctx.fillText).not.toHaveBeenCalled();
  expect(ctx.strokeText).toHaveBeenCalledWith("Outline", 0, 10);
  expect(ctx.lineWidth).toBe(2);
});

it("paints text with its authored gradient", () => {
  const gradient = {addColorStop: vi.fn()};
  const ctx = {...context(), fillText: vi.fn(), createLinearGradient: vi.fn(() => gradient), fillStyle: undefined as unknown};
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, {text: {content: "Gradient", size: 10,fontFamily:"Anta"}, fill: {kind: "linearGradient", x1: 0, y1: 0, x2: 20, y2: 0, stops: [{offset: 0, color: [1, 0, 0, 1]}, {offset: 1, color: [0, 0, 1, 1]}]}}, new Map());
  expect(ctx.fillStyle).toBe(gradient);
  expect(gradient.addColorStop).toHaveBeenCalledTimes(2);
});

it("raster text uses the same explicit lines with baseline coordinates", () => {
  const ctx = {...context(), fillText: vi.fn(), strokeText: vi.fn()};
  paintDrawingScene(ctx as unknown as CanvasRenderingContext2D, {width: 100, height: 100, nodes: [{
    transform: [1, 0, 0, 1, 0, 0], node: {kind: "text", x: textFixture.x, y: textFixture.y + textFixture.size, content: textFixture.content, size: textFixture.size},
    fill: {kind: "solid", color: [0, 0, 0, 1]}, stroke: {color: [1, 0, 0, 1], width: 2, cap: "butt", join: "miter"},
  }]});
  const calls = textFixture.lines.flatMap((line, index) => line ? [[line, textFixture.x, textFixture.baselines[index]]] : []);
  expect(ctx.fillText.mock.calls).toEqual(calls);
  expect(ctx.strokeText.mock.calls).toEqual(calls);
});

it("paints a PDF text layer through its explicit face and affine baseline", () => {
  const ctx = {...context(), font: "", fillText: vi.fn()};
  const expected = pdfTextFixture.expected;
  const node = {
    ...expected,
    y: -expected.text.size,
    text: {...expected.text, fontFamily: "Anta" as const},
    fill: {color: [0, 0, 0, 1]},
  };
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, node, new Map());
  expect(ctx.transform).toHaveBeenCalledWith(...expected.transform);
  expect(ctx.font).toBe(`${expected.text.size}px "${node.text.fontFamily}"`);
  expect(ctx.fillText).toHaveBeenCalledWith(expected.text.content, 0, 0);
});

it("clips in scene coordinates before a node transform and restores the clip", () => {
  const calls: unknown[][] = [];
  class ClipPath {
    rect(...bounds: number[]) {
      calls.push(["rect", ...bounds]);
    }
  }
  vi.stubGlobal("Path2D", ClipPath);
  const ctx = {
    save: () => calls.push(["save"]),
    restore: () => calls.push(["restore"]),
    clip: () => calls.push(["clip"]),
    transform: (...matrix: number[]) => calls.push(["transform", ...matrix]),
    fillText: (text: string) => calls.push(["paint", text]),
  } as unknown as CanvasRenderingContext2D;
  const layer = {
    transform: [0, 2, -2, 0, 80, 40],
    text: { content: "PDF", fontFamily: "Anta" },
    fill: { color: [0, 0, 0] },
  } as const;
  drawSceneNode(ctx, { ...layer, clipRect: [10, 20, 40, 30] }, new Map());
  drawSceneNode(ctx, layer, new Map());
  expect(calls).toEqual([
    ["save"], ["rect", 10, 20, 40, 30], ["clip"], ["transform", 0, 2, -2, 0, 80, 40], ["paint", "PDF"], ["restore"],
    ["save"], ["transform", 0, 2, -2, 0, 80, 40], ["paint", "PDF"], ["restore"],
  ]);
});

it("clips skewed PDF form corners in scene coordinates before the node transform", () => {
  const calls: unknown[][] = [];
  class ClipPath {
    moveTo(...point: number[]) { calls.push(["move", ...point]); }
    lineTo(...point: number[]) { calls.push(["line", ...point]); }
    closePath() { calls.push(["close"]); }
  }
  vi.stubGlobal("Path2D", ClipPath);
  const ctx = {
    save: () => calls.push(["save"]),
    restore: () => calls.push(["restore"]),
    clip: () => calls.push(["clip"]),
    transform: (...matrix: number[]) => calls.push(["transform", ...matrix]),
    fillText: (text: string) => calls.push(["paint", text]),
  } as unknown as CanvasRenderingContext2D;
  const quad = pdfOrientedFormFixture.polygon as [[number, number], [number, number], [number, number], [number, number]];
  const matrix = pdfOrientedFormFixture.matrix;
  drawSceneNode(ctx, { transform: matrix, clipPolygons: [quad], text: { content: "PDF", fontFamily: "Anta" }, fill: {color: [0, 0, 0]} }, new Map());
  expect(calls).toEqual([
    ["save"], ["move", ...quad[0]], ...quad.slice(1).map(point => ["line", ...point]), ["close"],
    ["clip"], ["transform", ...matrix], ["paint", "PDF"], ["restore"],
  ]);
});

it("clips compound PDF paths in canvas coordinates with the declared fill rule", () => {
  const ctx = {...context(), clip: vi.fn()};
  const layer = pdfPathClipFixture.layers[0] as Parameters<typeof drawSceneNode>[1];
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, {...layer, transform: [1, 0, 0, 1, 2, 3]}, new Map());
  expect(ctx.clip.mock.calls[0][0].svg).toContain("C");
  expect(ctx.clip.mock.calls[0][1]).toBe("evenodd");
  expect(ctx.clip.mock.invocationCallOrder[0]).toBeLessThan(ctx.transform.mock.invocationCallOrder[0]);
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, pdfPathClipFixture.layers[3] as Parameters<typeof drawSceneNode>[1], new Map());
  expect(ctx.clip.mock.calls[1][1]).toBe("nonzero");
});

it("repeats a pattern asset in layer space, unsmoothed and at the layer opacity, and keeps the stroke colour while the tile loads", () => {
  const image = { complete: true, naturalWidth: 2, naturalHeight: 2 } as HTMLImageElement, seen: Array<readonly [string, number, boolean]> = [];
  const matrices: number[][] = [], scales: number[][] = [], pattern = { setTransform: vi.fn() };
  vi.stubGlobal("DOMMatrix", class { constructor(values: number[]) { matrices.push(values); } scaleSelf(x: number, y: number) { scales.push([x, y]); return this; } });
  const ctx = { ...context(), globalAlpha: 1, imageSmoothingEnabled: true, createPattern: vi.fn(() => pattern), fill: vi.fn(() => { seen.push(["fill", ctx.globalAlpha, ctx.imageSmoothingEnabled]); }), strokeStyle: "" as unknown };
  const fill = { kind: "pattern", asset: "tile", width: 4, height: 6, transform: [1, 0, 0, 1, 3, 5] };
  const layer = { segments: fixture.segments, opacity: 0.5, fill, stroke: { width: 1, color: [1, 0, 0, 1], paint: { ...fill, asset: "absent" } } } as Parameters<typeof drawSceneNode>[1];
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D, layer, new Map([["data:tile", image]]), 1, new Map([["tile", "data:tile"]]));
  expect(ctx.createPattern).toHaveBeenCalledWith(image, "repeat");
  expect(matrices).toEqual([[1, 0, 0, 1, 3, 5]]);
  expect(scales).toEqual([[2, 3]]);
  expect(pattern.setTransform).toHaveBeenCalledTimes(1);
  expect(seen).toEqual([["fill", 0.5, false]]);
  expect([ctx.globalAlpha, ctx.imageSmoothingEnabled]).toEqual([1, true]);
  expect(ctx.strokeStyle).toBe("rgba(255, 0, 0, 0.5)");
});

it("applies each pattern opacity independently to fill and stroke", () => {
  const image = { complete: true, naturalWidth: 2, naturalHeight: 2 } as HTMLImageElement;
  vi.stubGlobal("DOMMatrix", class { scaleSelf() { return this; } });
  for (const row of patternOpacity) {
    const seen: number[] = [];
    const ctx = { ...context(), globalAlpha: 1, imageSmoothingEnabled: true, createPattern: () => ({ setTransform() {} }), fill: () => seen.push(ctx.globalAlpha), stroke: () => seen.push(ctx.globalAlpha) };
    const pattern = { kind: "pattern", asset: "tile", width: 2, height: 2, ...row.pattern };
    drawSceneNode(ctx as unknown as CanvasRenderingContext2D, { segments: fixture.segments as Parameters<typeof drawSceneNode>[1]["segments"], opacity: 0.5, fill: pattern, stroke: { width: 1, paint: { ...pattern, opacity: 0.75 } } }, new Map([["tile-src", image]]), 1, new Map([["tile", "tile-src"]]));
    expect(seen).toEqual([row.expected, 0.375]);
    expect(ctx.globalAlpha).toBe(1);
  }
});

it("applies patterned stroke opacity to its loading fallback",()=>{
 for(const row of pendingOpacity.cases){
  const ctx={...context(),strokeStyle:"" as unknown};
  const layer={segments:fixture.segments,opacity:pendingOpacity.layerOpacity,stroke:{width:1,color:pendingOpacity.strokeColor,paint:{kind:"pattern",asset:"tile",width:2,height:2,opacity:row.opacity}}} as Parameters<typeof drawSceneNode>[1];
  drawSceneNode(ctx as unknown as CanvasRenderingContext2D,layer,new Map(),1,new Map([["tile","pending"]]));
  expect(ctx.stroke).toHaveBeenCalledTimes(1);
  expect(ctx.strokeStyle, row.name).toBe(`rgba(255, 0, 0, ${row.alpha})`);
 }
});
