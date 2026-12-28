/** ♿️ WCAG 2.2 contrast: <https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio>; twin of the Rust module. */
import { fromRgb, linearChannel, toRgb, type Rgb } from "../🌈️spaces/🟦️.ts";

const LIGHTNESS_STEPS = 1000;

export type Rgba = readonly [number, number, number, number];

const unit = (value: number): number => Math.min(1, Math.max(0, value));

/** 💡️ Relative luminance of an opaque sRGB colour. */
export function relativeLuminance(rgb: Rgb): number {
  return 0.2126 * linearChannel(unit(rgb[0])) + 0.7152 * linearChannel(unit(rgb[1])) + 0.0722 * linearChannel(unit(rgb[2]));
}

/** 🪟️ `over` (straight alpha) painted on the opaque `under`, blended in encoded sRGB as browsers do. */
export function compositeColour(over: Rgba, under: Rgb): Rgb {
  const alpha = unit(over[3]);
  return [over[0] * alpha + under[0] * (1 - alpha), over[1] * alpha + under[1] * (1 - alpha), over[2] * alpha + under[2] * (1 - alpha)];
}

/** ⚖️ The ratio 1 to 21 of a possibly translucent foreground on an opaque background. */
export function contrastRatio(foreground: Rgba, background: Rgb): number {
  const first = relativeLuminance(compositeColour(foreground, background));
  const second = relativeLuminance(background);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}

/** ✅️ Success criteria 1.4.3, 1.4.6 and 1.4.11 for an unrounded ratio; WCAG has no AAA level for graphics. */
export function contrastVerdicts(ratio: number) {
  return { aaNormal: ratio >= 4.5, aaLarge: ratio >= 3, aaGraphics: ratio >= 3, aaaNormal: ratio >= 7, aaaLarge: ratio >= 4.5 };
}

/** 🔦️ A foreground that reaches a wanted ratio: its sRGB, OKLCH lightness and the ratio it has. */
export interface LightnessFix {
  readonly rgb: Rgb;
  readonly lightness: number;
  readonly ratio: number;
}

/** 🎯️ The 8-bit colour at an OKLCH lightness: hue kept, chroma kept as far as sRGB holds it there. */
function atLightness(lightness: number, chroma: number, hue: number): Rgb {
  let fit = toRgb("oklch", [lightness, chroma, hue]);
  if (!fit.inGamut) {
    let low = 0;
    let high = chroma;
    for (let round = 0; round < 20; round++) {
      const middle = (low + high) / 2;
      if (toRgb("oklch", [lightness, middle, hue]).inGamut) low = middle;
      else high = middle;
    }
    fit = toRgb("oklch", [lightness, low, hue]);
  }
  return [Math.round(fit.rgb[0] * 255) / 255, Math.round(fit.rgb[1] * 255) / 255, Math.round(fit.rgb[2] * 255) / 255];
}

/** 🎯️ The foreground with the smallest OKLCH lightness change that reaches `ratio` (the unchanged colour when it already does), as an 8-bit colour so the answer still passes as hex; `null` when no lightness does or the ratio is outside 1 to 21. */
export function nearestLightness(foreground: Rgba, background: Rgb, ratio: number): LightnessFix | null {
  if (!(ratio >= 1 && ratio <= 21)) return null;
  const rgb: Rgb = [foreground[0], foreground[1], foreground[2]];
  const [start, chroma, hue] = fromRgb("oklch", rgb) as [number, number, number];
  const current = contrastRatio(foreground, background);
  if (current >= ratio) return { rgb, lightness: start, ratio: current };
  const fix = (lightness: number): LightnessFix | null => {
    const candidate = atLightness(lightness, chroma, hue);
    const found = contrastRatio([...candidate, foreground[3]], background);
    return found >= ratio ? { rgb: candidate, lightness: fromRgb("oklch", candidate)[0]!, ratio: found } : null;
  };
  for (let step = 1; step <= LIGHTNESS_STEPS; step++) {
    const found: LightnessFix[] = [];
    for (const side of [-1, 1]) {
      let fails = unit(start + (side * (step - 1)) / LIGHTNESS_STEPS);
      let passes = unit(start + (side * step) / LIGHTNESS_STEPS);
      if (fails === passes) continue;
      let best = fix(passes);
      if (!best) continue;
      for (let round = 0; round < 20; round++) {
        const middle = (fails + passes) / 2;
        const closer = fix(middle);
        if (closer) [best, passes] = [closer, middle];
        else fails = middle;
      }
      found.push(best);
    }
    found.sort((a, b) => Math.abs(a.lightness - start) - Math.abs(b.lightness - start) || b.ratio - a.ratio);
    if (found[0]) return found[0];
  }
  return null;
}
