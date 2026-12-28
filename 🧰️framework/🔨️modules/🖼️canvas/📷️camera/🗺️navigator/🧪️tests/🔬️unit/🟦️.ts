/** 🧪️ Map layout, view quadrilateral, drags and keys against the shared cases, d3-scale and d3-polygon. */
import { describe, expect, test } from "bun:test";
import { polygonContains } from "d3-polygon";
import { scaleLinear } from "d3-scale";
import fixture from "../🧫️fixtures/🔣️.json";
import { rotatedWorldToScreen } from "../../../🔄️rotation/🟦️.ts";
import { navigatorDrag, navigatorKey, navigatorLayout, navigatorPress, navigatorToMap, navigatorToWorld, navigatorView, type ContentBox } from "../../🟦️.ts";

const near = (actual: unknown, expected: unknown): void => {
  if (typeof expected === "number") expect(actual as number).toBeCloseTo(expected, 6);
  else for (const [key, value] of Object.entries(expected as object)) near((actual as Record<string, unknown>)[key], value);
};

describe("navigator", () => {
  test("content and view in the small map", () => {
    for (const row of fixture.layouts as any[]) {
      const layout = navigatorLayout(row.content, row.camera, row.viewport, row.map, row.padding);
      near(layout.scale, row.scale);
      near(layout.offset, row.offset);
      near(navigatorView(layout, row.camera, row.viewport), row.view);
      const axis = scaleLinear().domain([0, 1]).range([layout.offset[0], layout.offset[0] + layout.scale]);
      near(navigatorToMap(layout, [37, 0])[0], axis(37));
      near(navigatorToWorld(layout, [37, 0])[0], axis.invert(37));
    }
  });
  test("press, drag and the grab inside the turned view", () => {
    for (const row of fixture.drags as any[]) {
      const layout = navigatorLayout(row.content, row.camera, row.viewport, row.map, row.padding);
      expect(polygonContains(navigatorView(layout, row.camera, row.viewport), row.press)).toBe(row.name === "inside");
      const pressed = navigatorPress(layout, row.camera, row.viewport, row.press);
      near(pressed.camera, row.pressed);
      const moved = navigatorDrag(pressed.drag, pressed.camera, row.move);
      near(moved, row.moved);
      if (row.name === "outside") near(rotatedWorldToScreen(pressed.camera, row.viewport, navigatorToWorld(layout, row.press)), [row.viewport[0] / 2, row.viewport[1] / 2]);
    }
  });
  test("keys", () => {
    for (const row of fixture.keys as any[]) near(navigatorKey(row.content as ContentBox, row.camera, row.viewport, row.key, row.shift), row.expected);
    for (const key of fixture.ignored) expect(navigatorKey(null, fixture.keys[0]!.camera, [800, 600], key, false)).toBeNull();
  });
});
