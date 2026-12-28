/** ♿️ The ink and line tokens of the chrome stay readable on every surface level, light and dark (WCAG 2.2 AA: 4.5:1 text, 3:1 lines and focus). */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "bun:test";
import { colord, extend } from "colord";
import a11y from "colord/plugins/a11y";
import theme from "./🔣️.json";

extend([a11y]);

const css = readFileSync(new URL("./🖌️ui/🎨️.css", import.meta.url), "utf8");
type Rgb = readonly [number, number, number];
const linear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const gamma = (v: number) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);
const oklab = ([r, g, b]: Rgb) => {
  const [x, y, z] = [r, g, b].map((v) => linear(v / 255));
  const l = Math.cbrt(0.4122214708 * x! + 0.5363325363 * y! + 0.0514459929 * z!);
  const m = Math.cbrt(0.2119034982 * x! + 0.6806995451 * y! + 0.1073969566 * z!);
  const s = Math.cbrt(0.0883024619 * x! + 0.2817188376 * y! + 0.6299787005 * z!);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s] as const;
};
const srgb = ([L, a, b]: readonly [number, number, number]): Rgb => {
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s].map((v) => Math.round(Math.min(1, Math.max(0, gamma(v))) * 255)) as unknown as Rgb;
};
const rgb = (token: string): Rgb => {
  const hex = (theme.colors as Record<string, string>)[token]!;
  return [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)) as unknown as Rgb;
};
const mix = (from: Rgb, to: Rgb, share: number): Rgb => {
  const a = oklab(from), b = oklab(to);
  return srgb([0, 1, 2].map((i) => a[i]! * (1 - share) + b[i]! * share) as unknown as [number, number, number]);
};
const srgbMix = (from: Rgb, to: Rgb, share: number): Rgb => [0, 1, 2].map((i) => Math.round(from[i]! * (1 - share) + to[i]! * share)) as unknown as Rgb;
const ratio = (ink: Rgb, ground: Rgb) => colord({ r: ink[0], g: ink[1], b: ink[2] }).contrast({ r: ground[0], g: ground[1], b: ground[2] });
const steps = readFileSync(new URL("./🎨️palette/🎨️.css", import.meta.url), "utf8");
const share = (name: string) => Number(new RegExp(`--${name}:\\s*([\\d.]+)%`).exec(steps)![1]) / 100;
const elementInk = (appearance: "light" | "dark", foreground: Rgb): Rgb => {
  const at = appearance === "light" ? 0 : 1;
  const paint = [...css.matchAll(/--element-paint: var\(--theme-\w+-chrome-border-element, var\(--color-([\w-]+)\)\);/g)][at]![1]!;
  const painted = [...css.matchAll(/--element-ink: color-mix\(in srgb, var\(--element-paint\) ([\d.]+)%, var\(--foreground\)\);/g)][at]![1]!;
  return srgbMix(foreground, rgb(paint), Number(painted) / 100);
};
const levels = ["base", "window", "pane", "panel", "dialog", "menu"] as const;

describe("chrome ink contrast", () => {
  for (const appearance of ["light", "dark"] as const) {
    const chrome = theme.appearances[appearance].chrome as unknown as Record<string, { token: string }>;
    const foreground = rgb(chrome.foreground!.token), base = rgb(chrome.base!.token), accent = rgb(chrome.activeBase!.token);

    it(`${appearance}: element ink, muted ink and normal lines stay readable on every level`, () => {
      for (const [k, level] of levels.entries()) {
        const ground = mix(base, foreground, k * share("level-shade-step"));
        expect([level, ratio(mix(elementInk(appearance, foreground), foreground, k * share("element-shade-step")), ground) >= 4.5]).toEqual([level, true]);
        expect([level, ratio(rgb(chrome.mutedForeground!.token), ground) >= 4.5]).toEqual([level, true]);
        expect([level, ratio(rgb(chrome.borderNormal!.token), ground) >= 3]).toEqual([level, true]);
      }
    });

    it(`${appearance}: the keyboard focus stroke is at least two pixels and stands out from every level`, () => {
      for (const [k, level] of levels.entries()) {
        const ground = mix(base, foreground, k * share("level-shade-step"));
        expect([level, ratio(srgbMix(foreground, accent, 0.75), ground) >= 3]).toEqual([level, true]);
      }
      expect(css).toMatch(/\[data-shared-border-segment\]\[data-shared-border-state="focus"\] \{ stroke: var\(--focus-stroke\); stroke-width: calc\(var\(--stroke-hairline\) \* 2\); \}/);
    });
  }
});
