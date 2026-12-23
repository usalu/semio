/** 🎯️ The reach fixtures, asserted on the TypeScript twin and against an independent set difference. */
import { expect, test } from "bun:test";
import { difference } from "lodash";
import fixture from "./🧫️fixtures/🔣️.json";
import { invertLayerSelection, selectAllLayers, type ReachLayer } from "../🟦️.ts";

const layers: readonly ReachLayer[] = fixture.layers;

test("select all reaches visible unlocked top-level layers", () => {
  expect(selectAllLayers(layers)).toEqual(fixture.selectAll);
});

test("invert selection removes every touched top-level layer", () => {
  for (const item of fixture.invert) {
    expect(invertLayerSelection(layers, item.selected)).toEqual(item.expected);
    const touched = item.selected.map((id) => (id === "child" ? "group" : id));
    expect(difference(fixture.selectAll, touched)).toEqual(item.expected);
  }
});
