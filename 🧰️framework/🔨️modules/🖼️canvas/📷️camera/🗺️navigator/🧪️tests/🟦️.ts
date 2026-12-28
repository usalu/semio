/** 🧭️ Overview coordinates, gesture ownership and navigation in the camera's rotated axes. */
import { expect, test } from "bun:test";
import { vec2 } from "gl-matrix";
import { navigatorDrag, navigatorKey, navigatorLayout, navigatorPress, navigatorView, type ContentBox } from "../🟦️.ts";
import type { ViewPoint } from "../../🔄️rotation/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const { view, padding } = fixture;
const point = (values: number[]): ViewPoint => [values[0]!, values[1]!];
const viewport = point(fixture.viewport);
const content = fixture.content as [number, number, number, number] satisfies ContentBox;
const layout = navigatorLayout(content, view, viewport, point(fixture.map), padding);

test("the visible polygon rotates around the document centre", () => {
  expect(navigatorView(layout, view, viewport)).toEqual(fixture.polygon.map(point));
  for (const degrees of fixture.degrees) {
    const actual = navigatorView(layout, { ...view, degrees }, viewport);
    for (const [index, corner] of fixture.polygon.entries()) {
      const expected = vec2.rotate(vec2.create(), [corner[0]!, corner[1]!], [60, 50], -degrees * Math.PI / 180);
      expect(actual[index]![0]).toBeCloseTo(expected[0], 4);
      expect(actual[index]![1]).toBeCloseTo(expected[1], 4);
    }
  }
});

test("pressing inside keeps the grab offset and pressing outside recentres", () => {
  for (const { from, to, center } of fixture.drag) {
    const start = navigatorPress(layout, view, viewport, point(from));
    const moved = navigatorDrag(start.drag, start.camera, point(to));
    expect([moved.x, moved.y]).toEqual(center);
  }
});

test("navigation keys preserve scale and leave other shortcuts alone", () => {
  for (const [key, shift, x, y] of fixture.keys) {
    expect(navigatorKey(content, view, viewport, String(key), Boolean(shift))).toEqual({ ...view, x: Number(x), y: Number(y) });
  }
  expect(navigatorKey(content, view, viewport, "Escape", false)).toBeNull();
});
