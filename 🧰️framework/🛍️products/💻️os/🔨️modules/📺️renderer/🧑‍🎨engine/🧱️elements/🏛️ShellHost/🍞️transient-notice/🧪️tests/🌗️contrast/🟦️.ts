/** 🌗️ Notice, prompt and pane text reach the WCAG AA ratio on their surface in the light and the dark theme. */
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const styling = "../../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🎨️palette/🎨️.css";
const palette = readFileSync(fileURLToPath(new URL(styling, import.meta.url)), "utf8");
const hex = (token: string): string => new RegExp(`--color-${token}: (#[0-9a-f]{6});`).exec(palette)![1]!;
const luminance = (color: string): number => {
  const [r, g, b] = [1, 3, 5].map((at) => parseInt(color.slice(at, at + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
};
const ratio = (a: string, b: string): number => {
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (high! + 0.05) / (low! + 0.05);
};

describe("readable in both themes", () => {
  for (const [theme, surface, inks] of [
    ["light", "light", ["dark", "danger-deep", "warning-deep"]],
    ["dark", "dark", ["light", "danger-bright", "warning"]],
  ] as const) {
    it(`${theme}: plain, error and warning text on the background`, () => {
      for (const ink of inks) expect(ratio(hex(ink), hex(surface)), `${ink} on ${surface}`).toBeGreaterThanOrEqual(4.5);
    });
  }

  it("dark text on the active surface", () => {
    expect(ratio(hex("dark"), hex("primary"))).toBeGreaterThanOrEqual(4.5);
  });
});
