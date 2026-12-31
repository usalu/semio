/** 🖌️ The material paint of the solid views: which colour a shape or solid with a coloured material takes on each theme, how the cut reads before what lies beyond it, and which faces are one surface.
 *
 * Only assets whose materials carry a `colour` are touched; every other shape keeps the tone ramp. All mixes are linear in sRGB ({@link mix}).
 *
 * - `light`: the colour as authored. `dark`: the colour mixed 0.12 toward the dark paper, then toward the ink in steps of 0.05 until its relative luminance reaches {@link DARK_FLOOR}.
 * - tonal depth (elevations and views, not plans or sections; never ground): a shape whose `tone` lies below the lightest tone its material has in the same picture is darkened toward `#001117` by {@link TONE_DEPTH} per unit of tone, at most {@link TONE_DEPTH_MAX}; authors so keep the depth they modelled in grey. No sun shadows are cast: a drawing shape carries no depth.
 * - cut (`cut: true`): mixed toward the ink of the theme by {@link CUT_INK}, ground materials by {@link CUT_GROUND}; translucent materials and glazing keep their colour.
 * - beyond: in a drawing that cuts anything but the ground, every shape that is not cut is mixed toward the paper by {@link BEYOND_PAPER}.
 *
 * @see ../../../🧬️schema/🟦️.ts — `Material.colour`, `Material.opacity`
 * @see ../../../🧪️tests/🎨️material-paint/🥒️.feature — the scenarios
 */
import type { Asset, Slug } from "../../../🧬️schema/🟦️.ts";
import { THEMES, type Theme, luminance, mix } from "../🖍️palette/🟦️.ts";

/** 🎛️ The display option `paint`: `material` paints the colour of the material where there is one, `tone` the grey ramp everywhere. */
export const PAINT_MODES = ["material", "tone"] as const;
/** 🧶️ One of {@link PAINT_MODES}. */
export type PaintMode = (typeof PAINT_MODES)[number];
/** 🌱️ The paint of a depiction that names none. */
export const DEFAULT_PAINT: PaintMode = "material";

/** 🌑️ The smallest relative luminance of a material colour on the dark theme. */
export const DARK_FLOOR = 0.09;
/** 🪨️ The share of the ink in a cut element. */
export const CUT_INK = 0.8;
/** 🟫️ The share of the ink in cut ground. */
export const CUT_GROUND = 0.45;
/** 🌫️ The share of the paper in what lies beyond a cut. */
export const BEYOND_PAPER = 0.22;
/** 🕶️ The darkening per unit of tone below the lightest tone of a material. */
export const TONE_DEPTH = 0.6;
/** 🚧️ The strongest tonal darkening. */
export const TONE_DEPTH_MAX = 0.35;
/** 🌍️ The material ids that are ground: cut, they read lighter than cut construction. */
export const GROUND_MATERIALS: readonly string[] = ["soil", "lawn", "gravel", "paving", "asphalt", "pavers", "turf"];

/** 🧪️ The paint a coloured material gives. */
export type MaterialPaint = { readonly colour: string; readonly opacity: number; readonly ground: boolean };

const PAINTS = new WeakMap<Asset["materials"], ReadonlyMap<Slug, MaterialPaint>>();

/** 🗂️ The paint of every coloured material of an asset; empty for an asset without colours. */
export function paintsOf(asset: Asset): ReadonlyMap<Slug, MaterialPaint> {
  let paints = PAINTS.get(asset.materials);
  if (paints === undefined) {
    paints = new Map(asset.materials.flatMap((m) => (m.colour === undefined ? [] : [[m.id, { colour: m.colour, opacity: m.opacity ?? 1, ground: GROUND_MATERIALS.includes(m.id) }] as const])));
    PAINTS.set(asset.materials, paints);
  }
  return paints;
}

/** 🌓️ The colour of a material on a theme. */
export function themedColour(theme: Theme, colour: string): string {
  if (theme === "light") return colour;
  const dimmed = mix(colour, THEMES.dark.background, 0.12);
  let out = dimmed;
  for (let step = 1; step <= 20 && luminance(out) < DARK_FLOOR; step++) out = mix(dimmed, THEMES.dark.ink, step * 0.05);
  return out;
}

/** 🕳️ The colour darkened by the tonal depth of a shape of tone `tone` whose material reaches `reference`. */
export function deepened(colour: string, tone: number, reference: number): string {
  const share = Math.min(TONE_DEPTH_MAX, Math.max(0, reference - tone) * TONE_DEPTH);
  return share === 0 ? colour : mix(colour, "#001117", share);
}

/** ✂️ The poché of a cut element. */
export const cutColour = (theme: Theme, colour: string, ground: boolean): string => mix(themedColour(theme, colour), THEMES[theme].ink, ground ? CUT_GROUND : CUT_INK);

/** 🔭️ The colour of an element beyond a cut. */
export const beyondColour = (theme: Theme, colour: string): string => mix(colour, THEMES[theme].background, BEYOND_PAPER);

/** 📏️ How many pen widths wide a filled shape must be on paper to keep an outline of ink; a narrower one would lose its colour under it. */
export const NARROW_PENS = 4;

/** 📏️ The mean width of the area rings bound, holes counted out: twice the area over the length of the edge. */
export function meanWidth(rings: readonly (readonly { readonly x: number; readonly y: number }[])[]): number {
  let area = 0;
  let edge = 0;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [p, q] = [ring[j]!, ring[i]!];
      area += p.x * q.y - q.x * p.y;
      edge += Math.hypot(q.x - p.x, q.y - p.y);
    }
  return edge > 0 ? Math.abs(area) / edge : 0;
}

/** 🕳️ The outline of a narrow shape: its own fill, deepened toward the ink of the theme, so it keeps its colour and stands off the paper on either theme. */
export const narrowTone = (theme: Theme, fill: string): string => mix(fill, THEMES[theme].ink, TONE_DEPTH_MAX);

/** 📏️ From how many pen widths of mean width on the outline of a filled shape is full ink. */
export const INKED_PENS = 6;

/** 🌗️ The outline colour of a filled shape `pens` pen widths wide, `null` for full ink: {@link narrowTone} up to {@link NARROW_PENS}, from there to {@link INKED_PENS} passing evenly into the ink, so neighbouring organs of nearly one width never differ visibly. */
export function outlineTone(theme: Theme, fill: string, pens: number): string | null {
  const share = Math.max(0, (pens - NARROW_PENS) / (INKED_PENS - NARROW_PENS));
  return share >= 1 ? null : mix(narrowTone(theme, fill), THEMES[theme].ink, share);
}

/** 🕸️ From which share of its edge hidden by narrow shapes of its own material a wide shape is part of their lacework and takes their outline. */
export const LACED_SHARE = 0.25;

/** 🕸️ The share of the edge of closed rings that is gone once the visible stretches are what is left of it. */
export function hiddenShare(rings: readonly (readonly { readonly x: number; readonly y: number }[])[], visible: readonly (readonly { readonly x: number; readonly y: number }[])[]): number {
  const length = (line: readonly { readonly x: number; readonly y: number }[]): number => line.reduce((sum, p, i) => (i === 0 ? 0 : sum + Math.hypot(p.x - line[i - 1]!.x, p.y - line[i - 1]!.y)), 0);
  const edge = rings.reduce((sum, ring) => sum + length(ring.length > 0 ? [...ring, ring[0]!] : ring), 0);
  return edge > 0 ? Math.min(1, Math.max(0, 1 - visible.reduce((sum, line) => sum + length(line), 0) / edge)) : 0;
}
