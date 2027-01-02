import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { ceilingSheetViewportV1 } from "./bim-acceptance-gaps.ts";
import fixture from "./bim-sheet-ceiling-acceptance.json";
import vectors from "./bim-sheet-arrange-acceptance-gap.vectors.json";

test("ceiling check rejects altered viewport placement, scale and crop", () => {
  using db = new Database(":memory:");
  const equal = db.query("SELECT json_extract(?1,'$.scale')=json_extract(?2,'$.scale') AND json_extract(?1,'$.crop') IS json_extract(?2,'$.crop') AND json_extract(?1,'$.position') IS json_extract(?2,'$.position') AS preserved");
  const baseline = { ...fixture.placed.viewports.viewport, ...vectors[0] };
  for (const row of vectors) {
    const placed = structuredClone(fixture.placed), reopened = structuredClone(fixture.placed);
    Object.assign(placed.viewports.viewport, baseline);
    Object.assign(reopened.viewports.viewport, row);
    expect((equal.get(JSON.stringify(baseline), JSON.stringify(row)) as {preserved:number}).preserved).toBe(Number(row.preserved));
    if (row.preserved) expect(ceilingSheetViewportV1(fixture.before, fixture.prepared, placed, reopened)).toEqual({sheetId:"sheet", viewId:"ceiling", viewportId:"viewport"});
    else expect(() => ceilingSheetViewportV1(fixture.before, fixture.prepared, placed, reopened)).toThrow("Reopened sheet lost viewport placement");
  }
});
