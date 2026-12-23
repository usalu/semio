/** 🧪️ The eased view shift against d3-ease, and which floating things are reported as covering the selection. */
// @vitest-environment jsdom
import { easeCubicOut } from "d3-ease";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { graphObscuringRects, graphViewShiftCamera } from "../🟦️.ts";

describe("graph view shift", () => {
  it.each(fixture.samples)("is where the eased move puts it after $elapsedMs ms", ({ elapsedMs, camera, done }) => {
    expect(graphViewShiftCamera(fixture.shift.from, fixture.shift.to, elapsedMs)).toEqual({ camera, done });
    const share = easeCubicOut(Math.min(1, elapsedMs / fixture.shift.to.durationMs));
    expect(camera.x).toBeCloseTo(fixture.shift.from.x + (fixture.shift.to.x - fixture.shift.from.x) * share, 9);
  });

  it("reports the panel over the selection and the minimap in container coordinates", () => {
    const { container: [left, top, width, height], selection, panel, minimap, rects } = fixture.obscuring;
    const box = (x: number, y: number, w: number, h: number) => () => ({ left: x, top: y, right: x + w, bottom: y + h, width: w, height: h, x, y }) as DOMRect;
    const host = document.body.appendChild(document.createElement("div"));
    const canvas = host.appendChild(document.createElement("canvas"));
    const floating = document.body.appendChild(document.createElement("div"));
    host.getBoundingClientRect = box(left!, top!, width!, height!);
    floating.getBoundingClientRect = box(panel[0]!, panel[1]!, panel[2]!, panel[3]!);
    document.elementFromPoint = (x, y) => (x >= panel[0]! && y >= panel[1]! ? floating : canvas);
    expect(graphObscuringRects(host, selection, minimap)).toEqual(rects);
  });
});
