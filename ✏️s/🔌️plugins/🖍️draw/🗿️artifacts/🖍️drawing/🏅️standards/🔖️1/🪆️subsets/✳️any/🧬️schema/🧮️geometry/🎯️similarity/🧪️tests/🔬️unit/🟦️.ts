/** 🧪️ "Select same" against the shared cases; exact paint equality is cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { isEqual } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { samePaint, similar, type Criterion, type Item, type Paint } from "../../🟦️";

const items = fixture.items as unknown as Item[];

describe("select same", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) expect<unknown>(similar(items, row.selected, row.criterion as Criterion)).toEqual(row.expected);
  });
  test("painted stroke cases", () => {
    const rows = fixture.paintedStroke.items as unknown as Item[];
    for (const row of fixture.paintedStroke.cases) expect<unknown>(similar(rows, row.selected, row.criterion as Criterion)).toEqual(row.expected);
    for (const a of rows) for (const b of rows) expect(samePaint(a.stroke!.paint, b.stroke!.paint, 0)).toBe(isEqual(a.stroke!.paint, b.stroke!.paint));
  });
  test("pattern opacity cases", () => {
    const rows = fixture.patternOpacity.items as unknown as Item[];
    for (const row of fixture.patternOpacity.cases) expect<unknown>(similar(rows, row.selected, row.criterion as Criterion)).toEqual(row.expected);
    for (const a of rows) for (const b of rows) expect(samePaint(a.fill, b.fill, 0)).toBe(isEqual(a.fill, b.fill));
  });
  test("without tolerance two paints are the same exactly when lodash finds them equal", () => {
    for (const a of items) for (const b of items) expect(samePaint(a.fill as Paint, b.fill as Paint, 0)).toBe(isEqual(a.fill, b.fill));
  });
});
