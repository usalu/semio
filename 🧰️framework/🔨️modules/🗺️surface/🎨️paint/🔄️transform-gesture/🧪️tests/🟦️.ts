/** 🧪️ The shared gesture fixture against the TypeScript twin, with `gl-matrix` as the independent oracle for the controls. */
import { describe as suite, expect, test } from "bun:test";
import { mat2d } from "gl-matrix";
import fixture from "../../🧪️tests/🧫️fixtures/🔄️transform-gesture/🔣️.json";
import { apply, controls, corners, cropDrag, cropKeyStep, describe, drag, focusName, hitTest, IDENTITY, initialState, keyStep, moveDelta, type CropHandle, type Frame, type FreeState, type Handle, type Matrix, type Point, surround } from "../🟦️.ts";

const frame = fixture.frame as unknown as Frame;
const close = (actual: readonly number[], expected: readonly number[]) => expected.forEach((value, index) => expect(actual[index]!).toBeCloseTo(value, 9));

function oracle(state: FreeState): number[] {
  const c = controls(frame, state)!;
  const out = [1, 0, 0, 1, 0, 0] as unknown as mat2d;
  mat2d.translate(out, out, [c.pivotX + c.translateX, c.pivotY + c.translateY]);
  mat2d.rotate(out, out, (c.rotationDegrees * Math.PI) / 180);
  mat2d.multiply(out, out, [1, 0, Math.tan((c.skewXDegrees * Math.PI) / 180), 1, 0, 0] as unknown as mat2d);
  mat2d.scale(out, out, [c.scaleX, c.scaleY]);
  mat2d.translate(out, out, [-c.pivotX, -c.pivotY]);
  return [...(out as unknown as number[])];
}

suite("transform gestures", () => {
  test("drags", () => {
    for (const row of fixture.drags) {
      const grid = (row as { grid?: number }).grid;
      const snap = grid ? (p: Point): Point => [Math.round(p[0] / grid) * grid, Math.round(p[1] / grid) * grid] : undefined;
      const state = drag(frame, initialState(frame), row.handle as Handle, row.from as unknown as Point, row.to as unknown as Point, row.modifiers, snap)!;
      close(state.delta, row.delta);
      if (row.pivot) close(state.pivot, row.pivot);
      close(oracle(state), state.delta);
    }
  });
  test("keys", () => {
    for (const row of fixture.keys) {
      const state = keyStep(frame, initialState(frame), row.focus, row.key, row.modifiers)!;
      close(state.delta, row.delta);
      if (row.pivot) close(state.pivot, row.pivot);
      close(oracle(state), state.delta);
    }
  });
  test("controls of a composed chain still compose to the delta on a rotated layer", () => {
    const turned: Frame = { ...frame, placement: [0.8, 0.6, -0.6, 0.8, 30, -12] };
    let state = initialState(turned);
    for (const [key, modifiers] of [["h", {}], [".", { shift: true }], ["ArrowDown", { alt: true, shift: true }], [".", { alt: true }]] as const) state = keyStep(turned, state, 0, key, modifiers)!;
    const c = controls(turned, state)!;
    const out = [1, 0, 0, 1, 0, 0] as unknown as mat2d;
    mat2d.translate(out, out, [c.pivotX + c.translateX, c.pivotY + c.translateY]);
    mat2d.rotate(out, out, (c.rotationDegrees * Math.PI) / 180);
    mat2d.multiply(out, out, [1, 0, Math.tan((c.skewXDegrees * Math.PI) / 180), 1, 0, 0] as unknown as mat2d);
    mat2d.scale(out, out, [c.scaleX, c.scaleY]);
    mat2d.translate(out, out, [-c.pivotX, -c.pivotY]);
    close(out as unknown as number[], state.delta);
  });
  test("hits", () => {
    for (const row of fixture.hits) expect(hitTest(frame, initialState(frame), IDENTITY, row.screen as unknown as Point, row.ctrl)).toEqual(row.handle as Handle | null);
    expect(corners(frame, frame.placement as Matrix)[0]).toEqual(apply(frame.placement as Matrix, [-50, -25]));
  });
  test("move offsets are whole pixels", () => {
    for (const row of fixture.moves) expect([...moveDelta(row.from as unknown as Point, row.to as unknown as Point, row.shift)]).toEqual(row.delta);
  });
  test("crop", () => {
    for (const row of fixture.crop.drags) expect(cropDrag(fixture.crop.rect, row.handle as CropHandle, row.from as unknown as Point, row.to as unknown as Point, row.shift)).toEqual(row.rect);
    for (const row of fixture.crop.keys) expect(cropKeyStep(fixture.crop.rect, row.key, row.modifiers)).toEqual(row.rect);
  });
  test("surrounds cover exactly what lies outside", () => {
    for (const row of fixture.surrounds) {
      const [left, top, right, bottom] = row.inner as [number, number, number, number], [width, height] = row.size as [number, number];
      const rects = surround([left, top, right, bottom], [width, height]);
      expect(rects).toEqual(row.rects as [number, number, number, number][]);
      const inside = Math.max(0, Math.min(right, width) - Math.max(left, 0)) * Math.max(0, Math.min(bottom, height) - Math.max(top, 0));
      expect(rects.reduce((sum, [x0, y0, x1, y1]) => sum + (x1 - x0) * (y1 - y0), 0)).toBe(width * height - inside);
    }
  });
  test("announcements", () => {
    const row = fixture.announcements;
    expect(focusName("en", row.focus)).toBe(row.en);
    expect(focusName("de", row.focus)).toBe(row.de);
    expect(describe("en", frame, initialState(frame))).toBe(row.describeEn);
    expect(describe("de", frame, initialState(frame))).toBe(row.describeDe);
  });
});
