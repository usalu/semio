/** 🧪️ Band schedules and shape rows against cases counted row by row. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { band, bandCount, shapeRows } from "../../🟦️";

describe("raster bands", () => {
  test("a canvas is covered once, in order", () => {
    for (const row of fixture.bands) {
      expect(bandCount(row.height)).toBe(row.bands.length);
      row.bands.forEach(([top, rows], index) => expect<unknown>(band(row.height, index)).toEqual({ top, rows }));
      expect(band(row.height, row.bands.length)).toBeNull();
    }
  });
  test("a band needs the rows of a shape within its margin", () => {
    for (const row of fixture.rows) expect<unknown>(shapeRows(row.top, row.bottom, { top: row.band[0]!, rows: row.band[1]! }, row.margin)).toEqual(row.rows && { first: row.rows[0], count: row.rows[1] });
  });
});
