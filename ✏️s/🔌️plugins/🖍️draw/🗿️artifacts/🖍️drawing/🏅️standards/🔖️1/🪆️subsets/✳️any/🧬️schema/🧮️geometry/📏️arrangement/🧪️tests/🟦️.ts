/** 🧪️ Target alignment and exact spacing against the shared cases, cross-checked with lodash ordering and bounds. */
import { describe, expect, test } from "bun:test";
import { sortBy } from "lodash";
import cases from "../../../../🧪️tests/🧫️fixtures/🧮️geometry/📏️arrangement/🎯️target.json";
import { arrangeWithin, space } from "../🟦️";

describe("arrangement against a target", () => {
  test("shared cases", () => {
    for (const row of cases.rows) {
      const result = row.gap === undefined ? arrangeWithin(row.bounds, row.target!, row.operation) : space(row.bounds, row.operation, row.gap, row.anchor!);
      expect(result).toEqual(row.deltas);
      if (row.gap === undefined || result === null) continue;
      const axis = row.operation === "spaceVertical" ? 1 : 0;
      const placed = sortBy(row.bounds.map((box, index) => [box[axis]! + result[index]![axis]!, box[axis + 2]!]), 0);
      placed.slice(1).forEach(([start], index) => expect(start! - placed[index]![0]! - placed[index]![1]!).toBeCloseTo(row.gap!, 9));
    }
  });
});
