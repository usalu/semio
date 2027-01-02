import assert from "node:assert/strict";
import { sheetArrangeFixtureV1, sheetArrangeViewportV1 } from "./bim-sheet-cropped-arrange-fixture.ts";

type Point = { x: number; y: number };
type Viewport = {
  sheet: string; view: string; scale: number; position: Point; crop: { min: Point; max: Point };
};
type Fixture = {
  model: Record<string, unknown> & { viewports: Record<string, Viewport> };
  orderedIds: string[];
  pageSize: number;
};

const pageSize = 64;
const viewportCount = 130;
const otherViewportId = "vp-pagination-excluded";

/** 📚 Creates an A2 Sheet with three outline pages and one viewport on a different Sheet. */
export function sheetPaginationFixtureV1(input: unknown): Fixture {
  const model = sheetArrangeFixtureV1(input);
  const original = model.viewports[sheetArrangeViewportV1] as Viewport;
  assert.ok(model.sheets["sh-sections"], "Expected the second House Sheet");
  const orderedIds = Array.from({length:viewportCount}, (_, index) =>
    "vp-pagination-" + String(index + 1).padStart(3, "0"));
  const viewports: Record<string, Viewport> = {
    [otherViewportId]: { ...original, sheet:"sh-sections", position:{x:140,y:20} },
  };
  for (let index = orderedIds.length - 1; index >= 0; index--) {
    viewports[orderedIds[index]!] = {
      sheet:original.sheet, view:original.view, scale:50,
      position:{x:30 + (index % 13) * 36,y:25 + Math.floor(index / 13) * 31},
      crop:{min:{x:0,y:0},max:{x:1,y:1}},
    };
  }
  return {model:{...model,viewports},orderedIds,pageSize};
}

/** 🔎 Checks the native Sheet export against the independently authored viewport identities and placement. */
export function verifySheetPaginationSnapshotV1(value: unknown, fixture: Fixture): readonly string[] {
  const rows = (value as {viewports?:Record<string,Viewport>} | null)?.viewports;
  assert.ok(rows && typeof rows === "object", "Expected exported viewports");
  const expected = fixture.model.viewports;
  assert.deepEqual(Object.keys(rows).sort(), Object.keys(expected).sort(), "Exported viewport identities differ");
  for (const [id, source] of Object.entries(expected)) {
    const row = rows[id]!;
    for (const key of ["sheet","view","scale","crop","position"] as const) {
      assert.deepEqual(row[key], source[key], "Viewport " + id + " changed " + key);
    }
  }
  return fixture.orderedIds;
}
