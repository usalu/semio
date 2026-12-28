/** 🧪️ Conversions, typed text, kept fields and printing against the shared cases; cross-checked live with color-convert, colord, d3-color and @asamuzakjp/css-color. */
import { describe, expect, test } from "bun:test";
import { convert } from "@asamuzakjp/css-color";
import { colord, extend } from "colord";
import labPlugin from "colord/plugins/lab";
import convertColour from "color-convert";
import { hsl as d3Hsl } from "d3-color";
import fixture from "../🧫️fixtures/🔣️.json";
import { COLOUR_CHANNELS, formatColour, fromRgb, parseColour, toRgb, type ColourModel, type Rgb } from "../../🟦️";

extend([labPlugin]);

const unit = (bytes: readonly number[]): Rgb => [bytes[0]! / 255, bytes[1]! / 255, bytes[2]! / 255];
const near = (actual: readonly number[], expected: readonly number[], tolerance: number, context: string) => {
  expect(actual.length, context).toBe(expected.length);
  for (const [index, value] of expected.entries()) expect(Math.abs(actual[index]! - value), `${context} [${index}] ${actual[index]} != ${value}`).toBeLessThanOrEqual(tolerance);
};
const models: readonly ColourModel[] = ["rgb", "hsl", "hsb", "hwb", "cmyk", "lab", "oklch"];

describe("colour spaces", () => {
  test("conversions match the oracles and return", () => {
    for (const row of fixture.colours) {
      const rgb = unit(row.rgb);
      for (const model of models) {
        near(fromRgb(model, rgb), row[model], model === "oklch" ? 0.002 : 0.001, `${row.hex} ${model}`);
        const back = toRgb(model, row[model]);
        near(back.rgb, rgb, 1e-4, `${row.hex} ${model} back`);
        expect(back.inGamut).toBe(true);
      }
    }
  });
  test("live cross-checks", () => {
    for (let step = 0; step < 64; step++) {
      const bytes: [number, number, number] = [(step * 37 + 11) % 256, (step * 101 + 3) % 256, (step * 53 + 200) % 256];
      const hex = `#${bytes.map(byte => byte.toString(16).padStart(2, "0")).join("")}`;
      const rgb = unit(bytes);
      near(fromRgb("hsl", rgb), convertColour.rgb.hsl.raw(bytes), 1e-6, `${hex} hsl`);
      const d3 = d3Hsl(hex);
      near(fromRgb("hsl", rgb), [d3.h, d3.s * 100, d3.l * 100], 1e-6, `${hex} d3`);
      near(fromRgb("lab", rgb), convert.colorToLab(hex).slice(0, 3), 1e-3, `${hex} lab`);
      const lab = colord(hex).toLab();
      near(fromRgb("lab", rgb), [lab.l, lab.a, lab.b], 0.05, `${hex} colord lab (D50 white rounded to 96.422/82.521)`);
      near(fromRgb("oklch", rgb), convert.colorToOklch(hex).slice(0, 3), 1e-2, `${hex} oklch`);
    }
  });
  test("typed colours", () => {
    for (const row of fixture.parse) {
      const parsed = parseColour(row.text);
      if (row.refusal) {
        expect(parsed, row.text).toEqual({ refusal: row.refusal } as never);
        continue;
      }
      if ("refusal" in parsed) throw new Error(`${row.text}: ${parsed.refusal}`);
      expect(parsed.model, row.text).toBe(row.model as ColourModel);
      expect(parsed.inGamut, row.text).toBe(row.inGamut!);
      near(parsed.values, row.values!, 1e-5, row.text);
      near(parsed.rgb.map(value => value * 255), row.rgb!, 0.02, row.text);
      near([parsed.alpha], [row.alpha!], 1e-6, row.text);
    }
  });
  test("what a colour cannot determine is kept", () => {
    for (const row of fixture.keep) near(fromRgb(row.model as ColourModel, unit(convertColour.hex.rgb.raw(row.hex.slice(1))), row.previous), row.values, 0.001, `${row.model} ${row.hex}`);
  });
  test("printing reads back", () => {
    for (const row of fixture.format) {
      const model = row.model as ColourModel;
      expect(formatColour(model, row.values, row.alpha)).toBe(row.text);
      const parsed = parseColour(row.text);
      if ("refusal" in parsed) throw new Error(row.text);
      expect(formatColour(model, parsed.values, parsed.alpha)).toBe(row.text);
      expect(COLOUR_CHANNELS[model].length).toBe(row.values.length);
    }
  });
});
