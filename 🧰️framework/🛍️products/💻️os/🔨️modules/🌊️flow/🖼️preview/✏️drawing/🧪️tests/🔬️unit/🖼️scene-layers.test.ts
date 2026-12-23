/** 🖼️ Preview layers of kernel scene nodes, placed like Three.js places them and painted by the shared canvas painter. */
import { expect, test } from "bun:test";
import { Matrix3, Vector2 } from "three";
import { drawSceneNode } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";
import fixture from "../🧫️fixtures/🖼️scene-layers/🔣️.json" with { type: "json" };

type Segment = { kind: string; to?: number[]; ctrl1?: number[]; ctrl2?: number[] };

/** 📍️ The segments placed by an SVG affine `[a,b,c,d,e,f]` through Three.js. */
const placed = (segments: readonly Segment[], [a, b, c, d, e, f]: readonly number[]): Segment[] => {
  const matrix = new Matrix3().set(a!, c!, e!, b!, d!, f!, 0, 0, 1);
  const at = (point: number[]) => new Vector2(point[0], point[1]).applyMatrix3(matrix).toArray();
  return segments.map((segment) => Object.fromEntries(Object.entries(segment).map(([key, value]) => [key, Array.isArray(value) ? at(value) : value])) as Segment);
};

/** 🎨️ The canvas calls the shared painter makes for one layer. */
const painted = (layer: object): unknown[][] => {
  const calls: unknown[][] = [];
  const context = new Proxy({ getTransform: () => ({ a: 1, b: 0, c: 0, d: 1 }) } as Record<string, unknown>, {
    get: (target, key: string) => target[key] ?? ((...values: unknown[]) => calls.push([key, ...values])),
    set: (target, key: string, value) => (calls.push(["set", key, value]), (target[key] = value), true),
  });
  const previous = globalThis.Path2D;
  try {
    globalThis.Path2D = class { rect() {} } as unknown as typeof Path2D;
    drawSceneNode(context as unknown as CanvasRenderingContext2D, layer, new Map());
  } finally {
    globalThis.Path2D = previous;
  }
  return calls;
};

for (const row of fixture.scene) test(row.name, () => {
  const clip = (row.node as { clip?: Segment[] }).clip;
  expect(row.layer.clipPaths?.[0]?.segments ?? null).toEqual(clip ? placed(clip, row.node.transform) : null);
  const text = row.node.node.kind === "text";
  const calls = painted({ ...row.layer, clipPaths: row.layer.clipPaths ?? undefined, ...(text ? { x: 2, y: 8, text: { content: "A", size: 12, fontFamily: "Anta" } } : { segments: row.node.node.segments }) });
  expect(calls.filter(([name]) => name === "clip").map((call) => call[2])).toEqual(clip ? ["nonzero"] : []);
  expect(calls.filter(([name]) => name === "fill").map((call) => call[2])).toEqual(!text && row.layer.fill ? [row.layer.fillRule] : []);
  expect(calls.some(([name]) => name === "fillText")).toBe(text && row.layer.fill !== null);
  expect(calls.some(([name]) => name === "strokeText")).toBe(text && row.layer.stroke !== null);
});

for (const row of fixture.replies) test(row.name, () => {
  const calls = painted({ ...row.layer, x: 2, y: 8, text: { content: "A", size: 12, fontFamily: "Anta" } });
  expect(calls.some(([name]) => name === "fillText")).toBe(row.body.fill !== null);
  expect(calls).toContainEqual(["set", "lineCap", row.body.stroke.cap]);
  expect(calls).toContainEqual(["set", "lineJoin", row.body.stroke.join]);
});
