/** 🎨️ The point-colour fixture against d3-array, the third-party median. */
import { expect, test } from "bun:test";
import { median } from "d3-array";
import dense from "../🧫️fixtures/🎨️dense-colours.json";
import fixture from "../🧫️fixtures/🎨️point-colours.json";

test("the fixture medians are d3-array's, rounded half up", () => {
  for (const { name, observations, median: expected } of fixture.cases) {
    expect([0, 1, 2].map((channel) => Math.round(median(observations, (colour) => colour[channel])!)), name).toEqual(expected);
  }
});

test("the dense fixture colours are d3-array's medians of the views that see the point", () => {
  for (const { name, point: [x, y, z], views, colour } of dense.cases) {
    const column = Math.round((2 * x!) / z! + 1);
    const row = Math.round((2 * y!) / z! + 1);
    const framed = z! > 0 && column >= 0 && row >= 0 && column < 4 && row < 4 ? views : [];
    const agreeing = framed.filter(({ depth }) => depth > 0 && Math.abs(depth - z!) <= 0.03 * z!);
    const seen = agreeing.length > 0 ? agreeing : framed;
    expect([0, 1, 2].map((channel) => Math.round(median(seen, (view) => view.rgb[channel]!) ?? 128)), name).toEqual(colour);
  }
});
