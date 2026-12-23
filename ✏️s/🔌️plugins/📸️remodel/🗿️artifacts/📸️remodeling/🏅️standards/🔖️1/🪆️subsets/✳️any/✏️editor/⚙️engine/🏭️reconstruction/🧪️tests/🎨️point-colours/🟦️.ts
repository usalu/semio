/** 🎨️ The point-colour fixture against d3-array, the third-party median. */
import { expect, test } from "bun:test";
import { median } from "d3-array";
import fixture from "../🧫️fixtures/🎨️point-colours.json";

test("the fixture medians are d3-array's, rounded half up", () => {
  for (const { name, observations, median: expected } of fixture.cases) {
    expect([0, 1, 2].map((channel) => Math.round(median(observations, (colour) => colour[channel])!)), name).toEqual(expected);
  }
});
