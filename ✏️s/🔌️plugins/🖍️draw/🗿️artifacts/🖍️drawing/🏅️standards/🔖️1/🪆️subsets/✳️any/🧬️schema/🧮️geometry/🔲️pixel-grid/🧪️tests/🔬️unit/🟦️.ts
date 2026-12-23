/** 🧪️ Pixel grid and pixel preview against the shared cases; the lines are cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { range } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { PIXEL_GRID_CAPACITY, pixelGridLines, pixelPreviewFrame } from "../../🟦️";

describe("pixel grid", () => {
  test("shared cases", () => {
    for (const row of fixture.lines) expect<unknown>(pixelGridLines(row.low, row.high, row.zoom)).toEqual(row.lines);
    for (const row of fixture.frames) expect<unknown>(pixelPreviewFrame(row.box as [number, number, number, number], row.maximum)).toEqual(row.frame);
  });
  test("counts like lodash and stops at the capacity", () => {
    expect<unknown>(pixelGridLines(-4.5, 7.5, 9)).toEqual(range(-4, 8));
    expect(pixelGridLines(0, 1e9, 9)).toHaveLength(PIXEL_GRID_CAPACITY);
  });
});
