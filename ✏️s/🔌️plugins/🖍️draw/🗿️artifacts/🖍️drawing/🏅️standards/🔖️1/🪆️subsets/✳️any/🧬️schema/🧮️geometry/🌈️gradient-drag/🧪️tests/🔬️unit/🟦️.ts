/** 🧪️ Drawn gradients against the shared cases; the layer coordinates are checked a second time with gl-matrix `mat2d`, mapping them back onto the dragged world points. */
import { describe, expect, test } from "bun:test";
import { mat2d, vec2 } from "gl-matrix";
import { inv, multiply } from "mathjs";
import cases from "../🧫️fixtures/🔣️.json";
import { drawnGradient, type GradientKind } from "../../🟦️";

type Point = [number, number];

function close(actual: unknown, expected: unknown, name: string): void {
  if (typeof expected === "number") return void expect(actual as number, name).toBeCloseTo(expected, 9);
  if (expected === null || typeof expected !== "object") return void expect(actual, name).toEqual(expected);
  expect(Object.keys(actual as object).sort(), name).toEqual(Object.keys(expected).sort());
  for (const [key, value] of Object.entries(expected)) close((actual as Record<string, unknown>)[key], value, name);
}

function inDocument(view: number[] | undefined, point: number[]): Point {
  if (!view) return point as Point;
  const [a, b, c, d, e, f] = view as [number, number, number, number, number, number];
  const [x, y] = multiply(inv([[a, c, e], [b, d, f], [0, 0, 1]]), [point[0]!, point[1]!, 1]) as number[];
  return [x!, y!];
}

describe("gradient drag", () => {
  test("shared cases", () => {
    for (const row of cases) {
      const matrix = row.matrix as [number, number, number, number, number, number];
      const view = (row as { view?: number[] }).view, start = inDocument(view, row.start), end = inDocument(view, row.end);
      const after = drawnGradient(row.fill as never, row.gradient as GradientKind, matrix, start, end, row.constrained);
      close(after, row.after, row.name);
      if (!after || row.constrained || (after.kind !== "linearGradient" && after.kind !== "radialGradient")) continue;
      const world = mat2d.fromValues(...matrix), inverse = mat2d.invert(mat2d.create(), world)!;
      const from = vec2.transformMat2d(vec2.create(), start, inverse), to = vec2.transformMat2d(vec2.create(), end, inverse);
      if (after.kind === "linearGradient") {
        [after.x1, after.y1, after.x2, after.y2].forEach((value, at) => expect(value, row.name).toBeCloseTo([...from, ...to][at]!, 4));
      } else expect(after.r).toBeCloseTo(vec2.distance(from, to), 4);
    }
  });
  test("refuses what is not a number", () => {
    expect(drawnGradient(null, "linear", [1, 0, 0, 1, 0, 0], [NaN, 0], [1, 1], false)).toBeNull();
    expect(drawnGradient(null, "linear", [NaN, 0, 0, 1, 0, 0], [0, 0], [1, 1], false)).toBeNull();
  });
});
