/** 🧪️ Ratios, verdicts and lightness fixes against the shared cases; cross-checked live with colord's accessibility plugin, which floors the ratio to two decimals. */
import { describe, expect, test } from "bun:test";
import { colord, extend } from "colord";
import a11yPlugin from "colord/plugins/a11y";
import fixture from "../🧫️fixtures/🔣️.json";
import { contrastRatio, contrastVerdicts, nearestLightness, relativeLuminance, type Rgba } from "../../🟦️";
import { fromRgb, parseColour, type Rgb } from "../../../🌈️spaces/🟦️";

extend([a11yPlugin]);

const rgbOf = (hex: string): Rgb => {
  const parsed = parseColour(hex);
  if ("refusal" in parsed) throw new Error(hex);
  return parsed.rgb;
};
const rgba = (hex: string, alpha: number): Rgba => [...rgbOf(hex), alpha];
const hexOf = (rgb: Rgb) => `#${rgb.map(value => Math.round(value * 255).toString(16).padStart(2, "0")).join("")}`;
const floored = (value: number) => Math.floor(value * 100) / 100;

describe("contrast", () => {
  test("ratios", () => {
    for (const row of fixture.pairs) {
      const ratio = contrastRatio(rgba(row.foreground, row.alpha), rgbOf(row.background));
      expect(Math.abs(ratio - row.ratio), JSON.stringify(row)).toBeLessThanOrEqual(row.alpha < 1 ? 0.05 : 0.01);
      if (row.alpha === 1) expect(floored(ratio)).toBe(colord(row.foreground).contrast(row.background));
      expect(Math.abs(relativeLuminance(rgbOf(row.painted)) - colord(row.painted).luminance())).toBeLessThanOrEqual(0.005);
    }
  });
  test("verdicts", () => {
    for (const { ratio, ...verdicts } of fixture.verdicts) expect(contrastVerdicts(ratio)).toEqual(verdicts);
  });
  test("grey fixes are the nearest passing grey", () => {
    for (const row of fixture.grey) {
      const fix = nearestLightness(rgba(row.foreground, row.alpha), rgbOf(row.background), row.wanted);
      expect(fix && hexOf(fix.rgb), JSON.stringify(row)).toBe(row.fix);
    }
  });
  test("chromatic fixes pass and keep the hue", () => {
    for (const row of fixture.chromatic) {
      const fix = nearestLightness(rgba(row.foreground, row.alpha), rgbOf(row.background), row.wanted);
      if (!fix) throw new Error(JSON.stringify(row));
      expect(colord(hexOf(fix.rgb)).contrast(row.background)).toBeGreaterThanOrEqual(floored(row.wanted));
      const [, chroma, hue] = fromRgb("oklch", fix.rgb);
      if (chroma! > 0.03) expect(Math.abs(hue! - fromRgb("oklch", rgbOf(row.foreground))[2]!), JSON.stringify(row)).toBeLessThan(3);
    }
  });
});
