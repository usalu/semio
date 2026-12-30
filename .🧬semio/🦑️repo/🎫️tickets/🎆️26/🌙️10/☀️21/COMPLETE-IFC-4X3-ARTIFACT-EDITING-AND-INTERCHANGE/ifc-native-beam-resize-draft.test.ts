import { expect, test } from "bun:test";
import cases from "./ifc-native-beam-resize-draft-cases.json";
import staged from "./ifc-native-beam-resize-stage-cases.json";

const decimal = /^[+-]?(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)(?:e[+-]?[0-9]+)?$/i;

function interpretedDimension(source: string, locale: string): number | null {
  if (new TextEncoder().encode(source).length > 64) return null;
  let input = source.trim();
  if (locale === "de" && !input.includes(".")) input = input.replace(",", ".");
  if (!decimal.test(input)) return null;
  const number = Number(input);
  return Number.isFinite(number) && number > 0 ? number : null;
}

test("localized beam dimension drafts convert to unambiguous positive numbers", () => {
  for (const { input, locale, value } of cases.cases) {
    expect(interpretedDimension(input, locale), JSON.stringify({ input, locale })).toBe(value);
  }
});

test("staged beam dimensions only enable one changed and complete submission", () => {
  for (const { id, fields, locale, ready, values } of staged.cases) {
    const actual = fields.map((input, index) => {
      if (input === null) return staged.baseline[index];
      if (typeof input === "number") return input > 0 && Number.isFinite(input) ? input : null;
      return interpretedDimension(input, locale);
    });
    expect(actual, id).toEqual(values);
    const changed = actual.some((value, index) => value !== staged.baseline[index]);
    expect(changed && actual.every((value) => value !== null), id).toBe(ready);
  }
});
