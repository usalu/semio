/** 🧪️ Harmonies against the shared cases; HSL turns are cross-checked live with colord. */
import { describe, expect, test } from "bun:test";
import { colord, extend } from "colord";
import harmoniesPlugin from "colord/plugins/harmonies";
import fixture from "../🧫️fixtures/🔣️.json";
import { harmony, type Harmony, type HueModel } from "../../🟦️";
import { parseColour, type Rgb } from "../../../🌈️spaces/🟦️";

extend([harmoniesPlugin]);

const rgbOf = (hex: string): Rgb => {
  const parsed = parseColour(hex);
  if ("refusal" in parsed) throw new Error(hex);
  return parsed.rgb;
};
const near = (actual: Rgb, hex: string, context: string) => {
  for (const [index, value] of rgbOf(hex).entries()) expect(Math.abs(actual[index]! - value) * 255, `${context} ${actual} != ${hex}`).toBeLessThanOrEqual(1);
};

describe("colour harmony", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) {
      const colours = harmony(row.kind as Harmony, row.model as HueModel, rgbOf(row.hex));
      expect(colours.length).toBe(row.colours.length);
      expect(colours.map(colour => colour.inGamut), `${row.kind} ${row.model} ${row.hex}`).toEqual(row.inGamut);
      for (const [index, colour] of colours.entries()) near(colour.rgb, row.colours[index]!, `${row.kind} ${row.model} ${row.hex} ${index}`);
    }
  });
  test("HSL tetradic and triadic agree with colord", () => {
    for (const hex of ["#e91e63", "#4caf50", "#123456"])
      for (const kind of ["triadic", "tetradic"] as const) {
        const colours = harmony(kind, "hsl", rgbOf(hex));
        for (const [index, expected] of colord(hex).harmonies(kind).entries()) near(colours[index]!.rgb, expected.toHex(), `${kind} ${hex} ${index}`);
      }
  });
});
