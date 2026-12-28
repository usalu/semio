/** 🧪️ The width tool in a zoomed and rotated view; `three` independently inverts the view. */
import { expect, test } from "bun:test";
import { Matrix3, Vector2 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import { flattenContour, widthDrag, widthHold, WidthPreparation } from "../../🟦️.ts";

const stops = (rows: number[][]) => rows.map(([at, left, right]) => ({ at: at!, left: left!, right: right! }));

test("presses and drags match the shared cases", () => {
  const [a, b, c, d, e, f] = fixture.matrix as [number, number, number, number, number, number];
  const back = new Matrix3().set(a, c, e, b, d, f, 0, 0, 1).invert();
  const document = (p: number[]): [number, number] => { const v = new Vector2(p[0], p[1]).applyMatrix3(back); return [v.x, v.y]; };
  const reach = fixture.reachPixels / Math.sqrt(Math.abs(a * d - b * c));
  const preparation = new WidthPreparation(fixture.path as never, 0.01);
  while (!preparation.advance());
  expect(preparation.progress()).toEqual([1, 1]);
  const contours = preparation.finish();
  for (const row of fixture.cases) {
    const authored = stops(row.stops), hold = widthHold(contours, fixture.width, authored, document(row.press), reach);
    if (row.index === null) { expect(hold).toBeNull(); continue; }
    expect([hold!.index, hold!.part as string]).toEqual([row.index, row.part!]);
    const result = widthDrag(contours, fixture.width, hold!, authored, document(row.release), row.moved, row.single);
    if (row.result === null) { expect(result).toBeNull(); continue; }
    expect(result!.length).toBe(row.result.length);
    stops(row.result).forEach((expected, k) => { for (const key of ["at", "left", "right"] as const) expect(result![k]![key]).toBeCloseTo(expected[key], 9); });
  }
});

test("an arc is flattened onto its circle", () => {
  const { path, center, radius } = fixture.arc, points = flattenContour(path as never, 0.01).points;
  for (const [x, y] of points) expect(Math.abs(Math.hypot(x - center[0]!, y - center[1]!) - radius)).toBeLessThan(0.02);
  expect(Math.max(...points.map(([, y]) => Math.abs(y)))).toBeGreaterThan(radius - 0.02);
});
