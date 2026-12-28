/** 🧪️ Appearance scaling against the shared cases; the factor is checked against the determinant mathjs computes. */
import { describe, expect, test } from "bun:test";
import { det } from "mathjs";
import fixture from "../🧫️fixtures/🔣️.json";
import { scaledCompositing, scaledStroke, storedFactor, transformFactor } from "../../🟦️";

describe("appearance scale", () => {
  test("factors", () => {
    for (const row of fixture.matrices) {
      const matrix = row.matrix as [number, number, number, number, number, number];
      const [a, b, c, d] = matrix;
      const factor = transformFactor(matrix);
      if (row.factor === null) expect(factor, row.name).toBeNull();
      else {
        expect(factor!, row.name).toBeCloseTo(row.factor, 9);
        expect(factor!, row.name).toBeCloseTo(Math.sqrt(Math.abs(det([[a, c], [b, d]]) as number)), 9);
      }
      expect(storedFactor(matrix, false), row.name).toBeCloseTo(row.keeping, 9);
      expect(storedFactor(matrix, true), row.name).toBe(1);
    }
    expect(transformFactor([NaN, 0, 0, 1, 0, 0])).toBeNull();
  });
  test("strokes", () => {
    for (const row of fixture.strokes) expect<unknown>(scaledStroke(row.stroke, row.factor), row.name).toEqual(row.after);
  });
  test("effects", () => {
    for (const row of fixture.effects) expect<unknown>(scaledCompositing(row.effects, row.factor), row.name).toEqual(row.after);
  });
});
