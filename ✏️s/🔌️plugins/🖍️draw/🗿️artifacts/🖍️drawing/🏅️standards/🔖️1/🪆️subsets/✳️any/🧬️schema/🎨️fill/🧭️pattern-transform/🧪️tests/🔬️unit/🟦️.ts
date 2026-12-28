/** 🧪️ Pattern transforms against the shared cases, which gl-matrix made, and against gl-matrix live. */
import { describe, expect, test } from "bun:test";
import { glMatrix, mat2d } from "gl-matrix";
import fixture from "../🧫️fixtures/🔣️.json";
import { composePatternTransform, decomposePatternTransform, type PatternTransform } from "../../🟦️";

const near = (actual: readonly number[], expected: readonly number[], context: string) => {
  expect(actual.length).toBe(expected.length);
  actual.forEach((value, index) => expect(Math.abs(value - expected[index]!), context).toBeLessThan(1e-9));
};

describe("pattern transform", () => {
  test("shared placements", () => {
    for (const row of fixture.placements) {
      const context = JSON.stringify(row.placement);
      near(composePatternTransform(row.placement)!, row.transform, context);
      near(Object.values(decomposePatternTransform(row.transform as PatternTransform)!), Object.values(row.placement), context);
    }
    for (const transform of fixture.refused) expect(decomposePatternTransform(transform as PatternTransform)).toBe(null);
    expect(composePatternTransform({ x: 0, y: 0, angle: 0, skew: 90, scaleX: 1, scaleY: 1 })).toBe(null);
  });

  test("any invertible matrix survives the round trip through gl-matrix", () => {
    glMatrix.setMatrixArrayType(Array);
    for (let angle = -170; angle <= 170; angle += 34) {
      const matrix = mat2d.fromRotation(mat2d.create(), (angle * Math.PI) / 180);
      mat2d.multiply(matrix, matrix, mat2d.fromValues(1, 0, 0.3, 1, 5, -2));
      mat2d.scale(matrix, matrix, [1.2, 0.7]);
      const transform = [...matrix] as PatternTransform;
      near(composePatternTransform(decomposePatternTransform(transform)!)!, transform, String(angle));
    }
  });
});
