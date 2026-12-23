/** 🧪️ Panel arithmetic and matrices against the shared cases, cross-checked with three.js and the host evaluator. */
import { describe, expect, test } from "bun:test";
import { Matrix3 } from "three";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎚️transform-panel/🔣️.json";
import { evaluate, optionIds, panelMatrix, panelOptions, referencePoint } from "../../🟦️";

describe("transform panel numbers", () => {
  test("expressions", () => {
    for (const row of cases.expressions) {
      const value = evaluate(row.source, row.current, row.unit);
      if (row.value === null) expect(value).toBeNull();
      else expect(value!).toBeCloseTo(row.value, 9);
    }
    for (const source of ["100/3", "(2+3)*4", "7-2*3", "-4*(1-6)/2"]) expect(evaluate(source, 0, "px")!).toBeCloseTo(Function(`return ${source}`)() as number, 9);
  });

  test("matrices keep the reference point three.js computes", () => {
    for (const row of cases.matrices) {
      const matrix = panelMatrix(row.field, row.bounds, row.reference, row.lock, row.value);
      if (row.matrix === null) { expect(matrix).toBeNull(); continue; }
      matrix!.forEach((entry, index) => expect(entry).toBeCloseTo(row.matrix![index]!, 9));
      if (row.field === "x" || row.field === "y") continue;
      const [x, y] = referencePoint(row.bounds, row.reference);
      const radians = (row.value * Math.PI) / 180;
      const [across, down] = [matrix![0], matrix![3]];
      const core = row.field === "rotation" ? new Matrix3().makeRotation(radians) : row.field === "skew" ? new Matrix3().set(1, Math.tan(radians), 0, 0, 1, 0, 0, 0, 1) : new Matrix3().makeScale(across, down);
      const oracle = new Matrix3().makeTranslation(x, y).multiply(core).multiply(new Matrix3().makeTranslation(-x, -y)).elements;
      [oracle[0], oracle[1], oracle[3], oracle[4], oracle[6], oracle[7]].forEach((entry, index) => expect(matrix![index]!).toBeCloseTo(entry!, 9));
    }
  });

  test("options", () => {
    for (const row of cases.options) {
      expect(panelOptions(row.ids)).toEqual(row.options);
      expect(panelOptions(optionIds(panelOptions(row.ids)))).toEqual(row.options);
    }
  });
});
