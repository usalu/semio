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
  test("without tolerance two paints are the same exactly when lodash finds them equal", () => {
    for (const a of items) for (const b of items) expect(samePaint(a.fill as Paint, b.fill as Paint, 0)).toBe(isEqual(a.fill, b.fill));
  });
});
