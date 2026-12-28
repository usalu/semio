/** 🎡️ Colour harmonies over a chosen hue model; twin of the Rust module. */
import { fromRgb, toRgb, type GamutColour, type Rgb } from "../🌈️spaces/🟦️.ts";

/** 🎡️ How many colours a monochromatic set has. */
export const MONOCHROMATIC_STEPS = 5;

/** 🧭️ The hue offsets in degrees after the base colour. */
export const HARMONY_OFFSETS = {
  complementary: [180],
  analogous: [-30, 30],
  triadic: [120, 240],
  splitComplementary: [150, 210],
  tetradic: [90, 180, 270],
  monochromatic: [],
} as const;

export type Harmony = keyof typeof HARMONY_OFFSETS;
/** 🧭️ The model whose hue is turned: HSL, or the perceptual OKLCH. */
export type HueModel = "hsl" | "oklch";

/** 🎨️ The base colour first, then the turned hues; a monochromatic set instead steps the lightness by a fifth, wrapping at 1. Colours outside sRGB are clipped and flagged. */
export function harmony(kind: Harmony, model: HueModel, rgb: Rgb): GamutColour[] {
  const [hue, lightness, full] = model === "hsl" ? [0, 2, 100] : [2, 0, 1];
  const base = fromRgb(model, rgb);
  const turned = (index: number, value: number): GamutColour => toRgb(model, base.map((old, at) => (at === index ? value : old)));
  const first: GamutColour = { rgb: [Math.min(1, Math.max(0, rgb[0])), Math.min(1, Math.max(0, rgb[1])), Math.min(1, Math.max(0, rgb[2]))], inGamut: true };
  if (kind === "monochromatic") return [first, ...Array.from({ length: MONOCHROMATIC_STEPS - 1 }, (_, step) => turned(lightness, ((base[lightness]! / full + (step + 1) / MONOCHROMATIC_STEPS) % 1) * full))];
  return [first, ...HARMONY_OFFSETS[kind].map(offset => turned(hue, base[hue]! + offset))];
}
