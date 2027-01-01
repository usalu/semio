/** 🎯️ "Select same": which layers share a paint, a stroke weight, an opacity, a font or a type with the selected ones; twin of the Rust module. */

export type Color = readonly [number, number, number, number];
export type Paint = { readonly kind: "solid"; readonly color: Color } | { readonly kind: "linearGradient" | "radialGradient" | "conicGradient"; readonly stops: readonly { readonly offset: number; readonly color: Color }[] } | { readonly kind: "pattern"; readonly key: string; readonly opacity: number } | null;
export type Item = { readonly id: string; readonly type: string; readonly fill: Paint; readonly stroke: { readonly paint: Exclude<Paint, null>; readonly width: number } | null; readonly opacity: number; readonly font: string | null };
export type Criterion = "fill" | "stroke" | "strokeWidth" | "type" | "appearance" | "opacity" | "font";

/** 🎚️ Half of one 8-bit step: colours that show the same count as the same. */
export const SIMILARITY_TOLERANCE = 1 / 510;

const near = (a: number, b: number, tolerance: number): boolean => Math.abs(a - b) <= tolerance;
const sameColor = (a: Color, b: Color, tolerance: number): boolean => a.every((channel, at) => near(channel, b[at]!, tolerance));

/** 🎨️ Whether two paints look alike; a gradient is compared by its kind and stops, not by where it lies. */
export function samePaint(a: Paint, b: Paint, tolerance: number): boolean {
  if (a === null || b === null) return a === b;
  if (a.kind === "solid") return b.kind === "solid" && sameColor(a.color, b.color, tolerance);
  if (a.kind === "pattern") return b.kind === "pattern" && a.key === b.key && near(a.opacity, b.opacity, tolerance);
  return a.kind === b.kind && "stops" in b && a.stops.length === b.stops.length && a.stops.every((stop, at) => near(stop.offset, b.stops[at]!.offset, tolerance) && sameColor(stop.color, b.stops[at]!.color, tolerance));
}

function matches(a: Item, b: Item, criterion: Criterion, tolerance: number): boolean {
  if (criterion === "type") return a.type === b.type;
  if (criterion === "opacity") return near(a.opacity, b.opacity, tolerance);
  if (criterion === "font") return a.font !== null && a.font === b.font;
  if (criterion === "fill") return samePaint(a.fill, b.fill, tolerance);
  const colour = a.stroke === null || b.stroke === null ? a.stroke === b.stroke : samePaint(a.stroke.paint, b.stroke.paint, tolerance);
  const weight = a.stroke === null || b.stroke === null ? a.stroke === b.stroke : near(a.stroke.width, b.stroke.width, 1e-9);
  if (criterion === "stroke") return colour;
  if (criterion === "strokeWidth") return weight;
  return colour && weight && samePaint(a.fill, b.fill, tolerance);
}

/** 🎯️ The ids of the items like any selected one, in the order of `items`; empty without a selection. */
export function similar(items: readonly Item[], selected: readonly string[], criterion: Criterion, tolerance = SIMILARITY_TOLERANCE): readonly string[] {
  const chosen = new Set(selected);
  const references = items.filter((item) => chosen.has(item.id));
  return items.filter((item) => references.some((reference) => matches(reference, item, criterion, tolerance))).map((item) => item.id);
}
