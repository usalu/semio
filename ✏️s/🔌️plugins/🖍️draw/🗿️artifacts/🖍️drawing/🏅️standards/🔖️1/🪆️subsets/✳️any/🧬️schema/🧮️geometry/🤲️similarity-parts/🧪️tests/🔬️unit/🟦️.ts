/** 🧪️ Similarity parts against the shared cases, recomposed with gl-matrix `mat2d`. */
import { describe, expect, test } from "bun:test";
import { mat2d } from "gl-matrix";
import cases from "../🧫️fixtures/🔣️.json";
import { similarityParts } from "../../🟦️";

describe("similarity parts", () => {
  test("shared cases", () => {
    for (const row of cases) {
      const parts = similarityParts(row.matrix as [number, number, number, number, number, number]);
      if (row.parts === null) { expect(parts, row.name).toBeNull(); continue; }
      expect(parts!.scale, row.name).toBeCloseTo(row.parts.scale, 9);
      expect(parts!.angle, row.name).toBeCloseTo(row.parts.angle, 9);
      const again = mat2d.fromTranslation(mat2d.create(), parts!.offset);
      mat2d.rotate(again, again, parts!.angle);
      mat2d.scale(again, again, [parts!.scale, parts!.scale]);
      row.matrix.forEach((value, at) => expect(again[at]!, row.name).toBeCloseTo(value, 4));
    }
  });
});
