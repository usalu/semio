/** 🧪️ Measure labels against the shared cases; under gl-matrix the label transform followed by the view is a pure zoom, so the text stays upright. */
import { describe, expect, test } from "bun:test";
import { mat2d } from "gl-matrix";
import fixture from "../🧫️fixtures/🔣️.json";
import { measureLines, measureSentence } from "../../🟦️";

type Matrix = [number, number, number, number, number, number];

describe("measure labels", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) {
      const view = row.view as Matrix;
      const lines = measureLines(row.selection as never, row.target as never, view, row.unitFactor, row.unit);
      expect(lines.length, row.name).toBe(row.lines.length);
      lines.forEach((line, at) => {
        const expected = row.lines[at]!;
        expect([line.label, line.side], row.name).toEqual([expected.label, expected.side]);
        [...line.from, ...line.to, ...line.transform].forEach((value, index) => expect(value, row.name).toBeCloseTo([...expected.from, ...expected.to, ...expected.transform][index]!, 9));
        const shown = mat2d.multiply(mat2d.create(), mat2d.fromValues(...view), mat2d.fromValues(...line.transform));
        expect(shown[1], row.name).toBeCloseTo(0, 5);
        expect(shown[2], row.name).toBeCloseTo(0, 5);
      });
    }
  });
  test("sentences for screen readers", () => {
    for (const row of fixture.sentences) expect(measureSentence(measureLines(row.selection as never, row.target as never, [1, 0, 0, 1, 0, 0], 1, "px"), row.name, row.words)).toBe(row.text);
  });
  test("refuses a unit factor that is not finite", () => {
    for (const factor of [NaN, Infinity]) expect(measureLines([0, 0, 10, 10], [30, 0, 40, 10], [1, 0, 0, 1, 0, 0], factor, "px")).toEqual([]);
  });
});
