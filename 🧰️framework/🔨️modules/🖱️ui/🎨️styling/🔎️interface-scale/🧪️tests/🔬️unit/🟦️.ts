/** 🧪️ Steps, clamping, neighbours and root font size against the shared cases; the nearest step is cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { minBy } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { clampInterfaceScale, INTERFACE_SCALE_STEPS, nextInterfaceScale, previousInterfaceScale, rootFontSize } from "../../🟦️.ts";

describe("interface scale", () => {
  test("steps and clamping", () => {
    expect([...INTERFACE_SCALE_STEPS] as number[]).toEqual(fixture.steps);
    for (const row of fixture.clamps) expect(clampInterfaceScale(row.percent)).toBe(row.step);
    for (let percent = 0; percent <= 260; percent++) expect(clampInterfaceScale(percent)).toBe(minBy([...INTERFACE_SCALE_STEPS].reverse(), (step) => Math.abs(step - percent))!);
    expect(clampInterfaceScale(Number.NaN)).toBe(100);
  });
  test("next, previous and root font size", () => {
    for (const row of fixture.neighbours) {
      expect(nextInterfaceScale(row.percent)).toBe(row.next);
      expect(previousInterfaceScale(row.percent)).toBe(row.previous);
    }
    for (const row of fixture.roots) expect(rootFontSize(row.percent)).toBeCloseTo(row.pixels, 9);
  });
});
