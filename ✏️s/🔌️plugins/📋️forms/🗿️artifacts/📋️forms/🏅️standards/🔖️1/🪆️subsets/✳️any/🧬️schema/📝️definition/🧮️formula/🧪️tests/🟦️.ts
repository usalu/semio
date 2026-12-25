import { describe, expect, test } from "bun:test";
import { evaluate } from "mathjs";
import fixture from "./🧫️fixtures/🔣️.json";
import { formatFormula, parseFormula } from "../🟦️.ts";
import { effectiveValues } from "../../../🧮️condition/🟦️.ts";
import { formsValueNumber } from "../../../🌱️value/🟦️.ts";
import { parseFormsJsonValue as parseFormsValue, parseFormsJsonCondition, parseFormsJsonDefinition } from "../../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

const values = (raw: Record<string, unknown>) => Object.fromEntries(Object.entries(raw).map(([key, value]) => [key, parseFormsValue(value)]));

describe("forms formulas", () => {
  test("shared cases", () => {
    for (const item of fixture.cases) {
      const expr = parseFormula(item.text)!;
      expect(formatFormula(expr)).toBe(item.canonical);
      expect(parseFormula(formatFormula(expr)!)).toEqual(expr);
      if ("expr" in item) expect(expr).toEqual(parseFormsJsonCondition(item.expr));
      const [step] = parseFormsJsonDefinition({ steps: fixture.steps }).steps;
      const result = effectiveValues([{ ...step!, blocks: [...step!.blocks, { id: "result", label: "Result", kind: "calculated", expression: expr }] }], values(item.values))["result"];
      expect(result === undefined ? null : result.kind === "text" ? result.value : formsValueNumber(result)).toEqual(item.result);
    }
    for (const error of fixture.errors) expect(parseFormula(error)).toBeUndefined();
  });

  test("arithmetic agrees with mathjs", () => {
    for (const item of fixture.cases) {
      if (typeof item.result !== "number") continue;
      expect(evaluate(item.text.replace(/\{(\w+)\}/g, "$1"), { ...item.values })).toBe(item.result);
    }
  });
});
