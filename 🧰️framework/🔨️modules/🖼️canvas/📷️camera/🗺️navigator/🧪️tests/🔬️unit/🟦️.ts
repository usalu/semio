/** 🧪️ Compares Draw navigator coordinates and pointer hits with D3. */
import { expect, test } from "bun:test";
import { polygonContains } from "d3-polygon";
import { scaleLinear } from "d3-scale";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { documentToScreen, type ViewPoint } from "../../../🔄️rotation/🟦️.ts";
import { navigatorDrag, navigatorLayout, navigatorPress, navigatorToMap, navigatorView, type ContentBox } from "../../🟦️.ts";

const { view, padding } = fixture;
const point = (values: number[]): [number, number] => [values[0]!, values[1]!];
const viewport = point(fixture.viewport), map = point(fixture.map);
const content = fixture.content as [number, number, number, number] satisfies ContentBox;
const layout = navigatorLayout(content, view, viewport, map, padding);
const axes = [
  scaleLinear().domain([content[0], content[2]]).range([padding, map[0] - padding]),
  scaleLinear().domain([content[1], content[3]]).range([padding, map[1] - padding]),
] as const;

test("projects the drawing and visible view into the padded map", () => {
  const polygon = navigatorView(layout, view, viewport);
  const corners: ViewPoint[] = [[30, 30], [70, 30], [70, 50], [30, 50]];
  expect(polygon).toEqual(corners.map(([x, y]) => [axes[0](x), axes[1](y)]));
  expect(navigatorToMap(layout, [37, 21])).toEqual([axes[0](37), axes[1](21)]);
});

test("presses inside the view keep the grab and outside presses recentre", () => {
  const polygon = navigatorView(layout, view, viewport).map(point => [point[0], point[1]] as [number, number]);
  for (const [index, { from, to, center }] of fixture.drag.entries()) {
    const press = point(from);
    const inside = polygonContains(polygon, press);
    expect(inside).toBe(index === 0);
    const opened = navigatorPress(layout, view, viewport, press);
    if (inside) expect(opened.camera).toEqual(view);
    else {
      const world: ViewPoint = [axes[0].invert(press[0]), axes[1].invert(press[1])];
      const screen = documentToScreen(opened.camera, viewport, world);
      expect(screen[0]).toBeCloseTo(viewport[0] / 2);
      expect(screen[1]).toBeCloseTo(viewport[1] / 2);
    }
    const moved = navigatorDrag(opened.drag, opened.camera, point(to));
    expect([moved.x, moved.y]).toEqual(center);
  }
});
