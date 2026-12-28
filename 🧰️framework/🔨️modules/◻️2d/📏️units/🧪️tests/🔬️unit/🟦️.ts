/** 🧪️ Factors, display text, typed values and the round trip rule against the shared cases, mathjs and `Intl.NumberFormat`. */
import { describe, expect, test } from "bun:test";
import { unit } from "mathjs";
import fixture from "../🧫️fixtures/🔣️.json";
import { commitLength, evaluate, formatLength, formatNumber, UNITS, unitFactor } from "../../🟦️.ts";

describe("length units", () => {
  test("one factor table", () => {
    expect(UNITS.map(([name]) => name) as string[]).toEqual(fixture.factors.map((row) => row.unit));
    for (const row of fixture.factors) expect(unitFactor(row.unit)!).toBeCloseTo(row.factor, 9);
    for (const name of ["mm", "cm"]) expect(unitFactor(name)!).toBeCloseTo(unit(1, name).toNumber("inch") * 96, 9);
  });
  test("display text per locale", () => {
    for (const row of fixture.formats) expect(formatLength(row.pixels, row.unit, row.locale)).toBe(row.text);
    for (let at = -50; at < 50; at++) {
      const value = at * 13.0517 + 0.001234;
      for (const locale of ["en-US", "de-DE"]) {
        const reference = new Intl.NumberFormat(locale, { maximumFractionDigits: 3, useGrouping: false }).format(value);
        expect(formatNumber(value, 3, locale.slice(0, 2))).toBe(reference === "-0" ? "0" : reference);
      }
    }
    for (const row of fixture.unshown) expect(formatLength(row.pixels, row.unit, "en")).toBeNull();
  });
  test("typed values with units and sums", () => {
    for (const row of fixture.parses) {
      const value = evaluate(row.text, row.current, row.unit);
      if (row.value === null) expect(value).toBeNull();
      else expect(value!).toBeCloseTo(row.value, 6);
    }
  });
  test("round trip", () => {
    for (const row of fixture.commits) expect(commitLength(row.text, row.current, row.unit, row.locale)!).toBeCloseTo(row.value, 9);
    for (const [name] of UNITS) {
      for (const locale of ["en", "de"]) {
        const shown = formatLength(123.456789, name, locale)!;
        expect(commitLength(shown, 123.456789, name, locale)).toBe(123.456789);
        expect(formatLength(evaluate(shown, 0, name)!, name, locale)).toBe(shown);
      }
    }
  });
});
