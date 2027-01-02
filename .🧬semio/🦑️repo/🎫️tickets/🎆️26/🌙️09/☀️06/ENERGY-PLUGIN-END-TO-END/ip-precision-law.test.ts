import { expect, test } from "bun:test";
import Decimal from "decimal.js";

test("rounding the held display value changes a valid unchanged design", () => {
  const raw = new Decimal("0.000123456789123");
  const factor = new Decimal(3600);
  const oldHeld = raw.times(factor).toDecimalPlaces(9);
  expect(oldHeld.div(factor).eq(raw)).toBe(false);
  expect(oldHeld.div(factor).toString()).toBe("0.00012345678916666666667");
});

test("small finite values stay distinguishable from zero before IP formatting", () => {
  const raw = new Decimal("0.00000000000001");
  const scaled = raw.times(3600);
  expect(scaled.toDecimalPlaces(9).isZero()).toBe(true);
  expect(scaled.isZero()).toBe(false);
});

test("unchanged status requires finite input and matching current baseline", () => {
  const mayPreserve = (typed: string, shown: string, baseline: number, current: number) =>
    typed.trim().length > 0 && Number.isFinite(Number(typed)) && typed.trim() === shown && Object.is(baseline, current);
  expect(mayPreserve("0.1", "0.1", 1, 1)).toBe(true);
  expect(mayPreserve("0.2", "0.1", 1, 1)).toBe(false);
  expect(mayPreserve("0.1", "0.1", 1, 2)).toBe(false);
  expect(mayPreserve("", "", 1, 1)).toBe(false);
  expect(mayPreserve("NaN", "NaN", 1, 1)).toBe(false);
});

test("schema-defined cases preserve only finite current unchanged values", async () => {
  const { default: Ajv } = await import("ajv");
  const cases = await Bun.file(new URL("./ip-precision-vectors.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./ip-precision-vectors.schema.json", import.meta.url)).json();
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const c of cases) {
    const finite = c.typed.trim() !== "" && Number.isFinite(Number(c.typed));
    const same = new Decimal(c.baseline).eq(new Decimal(c.current));
    expect(finite && same && c.typed.trim() === c.shown).toBe(c.expected);
  }
});
