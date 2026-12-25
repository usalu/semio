import { describe, expect, test } from "vitest";
import fixture from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json";
import { declaredWireRow, editRowOptIn, paletteInsertRow, selectionDeleteRow } from "../🟦️.ts";

const capabilities = JSON.stringify({ editRows: fixture.editRows });
const world = { x: 12, y: -4 };

describe("opted-in node graph rows", () => {
  test("nothing is opted in without a declaration or an editable scene", () => {
    for (const [json, editable] of [[undefined, true], ["not json", true], ['{"engine":"flow"}', true], [capabilities, false]] as const) {
      const optIn = editRowOptIn(json, editable);
      expect(paletteInsertRow(optIn, "atom", world)).toBeNull();
      expect(declaredWireRow(optIn, { node: "n", port: "p", direction: "output", ...world })).toBeNull();
      expect(selectionDeleteRow(optIn, ["n"], [])).toBeNull();
    }
  });

  test("declared scenes send the shared rows", () => {
    const optIn = editRowOptIn(capabilities, true);
    for (const entry of fixture.palette) expect(paletteInsertRow(optIn, entry.payload, world)).toEqual(entry.row);
    for (const entry of fixture.wires) expect(declaredWireRow(optIn, { node: "n", port: "p", direction: entry.direction as "input" | "output", ...world })).toEqual(entry.row);
    expect(selectionDeleteRow(optIn, ["n"], ["wire"])).toEqual(fixture.deletion);
    expect(selectionDeleteRow(optIn, [], [])).toBeNull();
  });
});
