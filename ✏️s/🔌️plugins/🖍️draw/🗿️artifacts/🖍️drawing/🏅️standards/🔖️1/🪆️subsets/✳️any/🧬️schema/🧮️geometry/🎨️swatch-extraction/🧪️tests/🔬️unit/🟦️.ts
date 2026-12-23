/** 🧪️ Swatch extraction against the shared cases; first appearance is cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { uniqBy } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { colorKey, extractSwatches, type Color, type Painted } from "../../🟦️";

const layers = fixture.layers as unknown as Painted[];

describe("swatch extraction", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) expect<unknown>(extractSwatches(layers, row.kept as unknown as Color[], row.capacity)).toEqual(row.swatches);
  });
  test("keeps the first appearance of every visible colour", () => {
    const visible = layers.flatMap((layer) => (layer.stroke ? [...layer.fills, layer.stroke] : [...layer.fills])).filter((color) => color[3] > 0);
    expect<unknown>(extractSwatches(layers, [], 100)).toEqual(uniqBy(visible, colorKey));
  });
});
