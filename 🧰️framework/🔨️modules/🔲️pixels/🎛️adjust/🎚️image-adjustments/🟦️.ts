/** 🎚️ The six image adjustment sliders as an ordered list of the integer effects, so the canvas and every export derive the same pixels. Twin of `🦀️.rs`. */
import type { Effect } from "../🧬️schema/🟦️.ts";

export type ImageAdjustments = { readonly brightness: number; readonly contrast: number; readonly saturation: number; readonly hue: number; readonly warmth: number; readonly invert: boolean };

export const NEUTRAL_ADJUSTMENTS: ImageAdjustments = Object.freeze({ brightness: 0, contrast: 0, saturation: 0, hue: 0, warmth: 0, invert: false });
const LIMITS = [["brightness", 100], ["contrast", 100], ["saturation", 100], ["hue", 180], ["warmth", 100]] as const;

/** ✅️ The first slider outside its range or not a whole number, else `null`. */
export function adjustmentRefusal(adjust: ImageAdjustments): (typeof LIMITS)[number][0] | null {
  return LIMITS.find(([name, limit]) => !(Number.isInteger(adjust[name]) && Math.abs(adjust[name]) <= limit))?.[0] ?? null;
}

const curve = (points: [[number, number], [number, number]]): Effect => ({ kind: "curves", channel: "rgb", points });

/** 🪜️ The effects in application order: brightness, contrast, hue and saturation, warmth, inversion. A neutral slider adds nothing. */
export function adjustmentEffects(adjust: ImageAdjustments): Effect[] {
  const refused = adjustmentRefusal(adjust);
  if (refused !== null) throw new RangeError(`Image adjustment out of range: ${refused}`);
  const effects: Effect[] = [];
  const { brightness, contrast, saturation, hue, warmth, invert } = adjust;
  const shift = Math.abs(brightness);
  if (brightness > 0) effects.push(curve([[0, shift], [255 - shift, 255]]));
  else if (brightness < 0) effects.push(curve([[shift, 0], [255, 255 - shift]]));
  const edge = Math.floor((Math.abs(contrast) * 127 + 50) / 100);
  if (contrast > 0) effects.push(curve([[edge, 0], [255 - edge, 255]]));
  else if (contrast < 0) effects.push(curve([[0, edge], [255, 255 - edge]]));
  if (hue !== 0 || saturation !== 0) effects.push({ kind: "hueSaturation", hue, saturation, lightness: 0 });
  if (warmth !== 0) {
    const amount = Math.sign(warmth) * Math.floor((Math.abs(warmth) + 1) / 2);
    effects.push({ kind: "colorBalance", shadows: [0, 0, 0], midtones: [amount, 0, -amount], highlights: [0, 0, 0], preserveLuminosity: true });
  }
  if (invert) effects.push(curve([[0, 255], [255, 0]]));
  return effects;
}

/** 🔑️ The part of a derived-pixel cache key that names the adjustments, empty for neutral ones. The version changes with the mapping above. */
export function adjustmentCacheKey(adjust: ImageAdjustments): string {
  const { brightness, contrast, saturation, hue, warmth, invert } = adjust;
  if (!brightness && !contrast && !saturation && !hue && !warmth && !invert) return "";
  return `adjust1:${brightness},${contrast},${saturation},${hue},${warmth},${invert ? 1 : 0}`;
}
