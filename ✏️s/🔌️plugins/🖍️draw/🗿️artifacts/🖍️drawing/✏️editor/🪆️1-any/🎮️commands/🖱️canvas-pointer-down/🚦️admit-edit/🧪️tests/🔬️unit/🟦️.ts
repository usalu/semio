/** 🧪️ The layers one shared edit carries, checked on both sides of every row against `fits`; no library covers the store's limits. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { fits } from "../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🧮️edit-limits/🟦️.ts";
import { layersThatFit } from "../../🟦️.ts";

describe("layers that fit one edit of a shared drawing", () => {
  for (const row of fixture.cases) test(row.name, () => {
    const edit = (layers: number) => Array.from({ length: layers }, () => row.perLayer).flat();
    expect(layersThatFit(row.perLayer)).toBe(row.layers);
    if (row.layers > 0) expect(fits(edit(row.layers))).toBe(true);
    expect(fits(edit(row.layers + 1))).toBe(false);
  });
});
