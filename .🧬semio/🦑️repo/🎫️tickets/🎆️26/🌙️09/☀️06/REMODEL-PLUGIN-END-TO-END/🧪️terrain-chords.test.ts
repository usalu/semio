import { expect, test } from "bun:test";
import { TERRAIN_VIEW_CHORDS, terrainViewForChord } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/🟦️.ts";
import cases from "./🧫️terrain-chords.json";

test("terrain view chords match their advertised unmodified keys", () => {
  for (const row of cases) {
    expect(terrainViewForChord({ key: row.key, ctrlKey: false, altKey: false, metaKey: false, shiftKey: false })).toBe(row.view);
    expect(TERRAIN_VIEW_CHORDS[row.view as keyof typeof TERRAIN_VIEW_CHORDS].label).toBe(row.label);
    expect(terrainViewForChord({ key: row.key, ctrlKey: false, altKey: false, metaKey: false, shiftKey: true })).toBeNull();
    expect(terrainViewForChord({ key: row.key, ctrlKey: true, altKey: false, metaKey: false, shiftKey: false })).toBeNull();
  }
  expect(terrainViewForChord({ key: "z", ctrlKey: false, altKey: false, metaKey: false, shiftKey: false })).toBeNull();
});
