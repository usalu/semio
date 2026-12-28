/** 🫧️ Which layers a blob stroke unites with; the union itself is a region resolve. Twin of the Rust module. */
import { SIMILARITY_TOLERANCE, type Color } from "../🎯️similarity/🟦️.ts";

export type Box = readonly [number, number, number, number];
/** 🎨️ What the blob brush needs to know of one layer. */
export type Candidate = { readonly id: string; readonly locked: boolean; readonly visible: boolean; readonly fill: Color | null; readonly stroked: boolean; readonly plain: boolean; readonly bounds: Box };

const touches = (a: Box, b: Box): boolean => [...a, ...b].every(Number.isFinite) && a[2] >= 0 && a[3] >= 0 && b[2] >= 0 && b[3] >= 0 && a[0] <= b[0] + b[2] && b[0] <= a[0] + a[2] && a[1] <= b[1] + b[3] && b[1] <= a[1] + a[3];

/** 🫂️ The ids to unite with a stroke of the solid `fill` covering `bounds` as `[x, y, width, height]`, in the order given: unlocked, visible, unstroked, plain layers of that colour whose bounds touch. */
export function targets(candidates: readonly Candidate[], fill: Color, bounds: Box): string[] {
  return candidates.filter((candidate) => !candidate.locked && candidate.visible && !candidate.stroked && candidate.plain && candidate.fill !== null && candidate.fill.every((value, at) => Math.abs(value - fill[at]!) <= SIMILARITY_TOLERANCE) && touches(candidate.bounds, bounds)).map((candidate) => candidate.id);
}
