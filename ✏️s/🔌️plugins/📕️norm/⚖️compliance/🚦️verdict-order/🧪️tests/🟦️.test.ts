/** 🧪️ The TypeScript verdict order over the same vectors as the Rust and Python twins. */
import { describe, expect, test } from "bun:test";
import vectors from "../🧫️fixtures/⚖️governing/🔣️.json";
import { governing, reportedUtilisation, severity, verdictOrder, type Verdict } from "../🟦️";
import ratios from "../🧫️fixtures/📶️reported-utilisation/🔣️.json";

describe("verdict order", () => {
  for (const item of vectors.cases) {
    test(item.id, () => {
      const best = governing(item.checks as (Verdict & { id: string })[], (check) => check);
      expect(best?.id ?? null).toBe(item.governing);
    });
  }
  test("the schema order is the severity order", () => {
    expect([...verdictOrder].sort((a, b) => severity(b) - severity(a))).toEqual([...verdictOrder]);
    expect(() => severity("passed" as never)).toThrow();
  });
});

describe("reported utilisation", () => {
  for (const item of ratios.cases) {
    test(item.id, () => {
      const checks = item.checks as (Verdict & { id: string })[];
      expect(governing(checks, (check) => check)?.id ?? null).toBe(item.governing);
      expect(reportedUtilisation(checks, (check) => check)).toBe(item.reported);
    });
  }
});
