/** 🧪️ Pick depth against the shared cases, cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { uniq } from "lodash";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🪆️pick-depth/🔣️.json";
import { below, picked, step } from "../../🟦️";

describe("pick depth", () => {
  test("shared cases", () => {
    for (const row of cases.picked) expect(picked(row.chain, row.context, row.deep)).toBe(row.id);
    for (const row of cases.below) {
      expect(below(row.candidates, row.current)).toBe(row.id);
      if (row.current === null) expect(below(row.candidates, null)).toBe(uniq(row.candidates)[0] ?? null);
    }
    for (const row of cases.step) expect(step(row.siblings, row.current, row.backwards)).toBe(row.id);
  });
});
