/** 🏷️ The measure lines with their lengths, upright labels under any view and the sentence a screen reader hears; twin of the Rust module. */
import { inverse } from "../🟦️.ts";
import { boxDistances } from "../📏️measure/🟦️.ts";

type Point = [number, number];
type Box = [number, number, number, number];
type Matrix = [number, number, number, number, number, number];
const SIDES = ["left", "right", "top", "bottom", "horizontal", "vertical"] as const;
export type MeasureSide = (typeof SIDES)[number];
export interface MeasureLine { readonly from: Point; readonly to: Point; readonly label: string; readonly side: MeasureSide; readonly transform: Matrix }
/** 🗣️ The localized templates: `distance` with `{name}` and `{distances}`, `none` with `{name}`, `sides` with `{length}` in the order of {@link MeasureSide}. */
export interface MeasureWords { readonly distance: string; readonly none: string; readonly sides: readonly string[] }

const holds = (outer: Box, inner: Box): boolean => outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3];

/** 📏️ The lines between two boxes `[left, top, right, bottom]` under the document-to-screen matrix `view`. */
export function measureLines(selection: Box, target: Box, view: Matrix, unitFactor: number, unit: string): MeasureLine[] {
  const back = unitFactor > 0 && Number.isFinite(unitFactor) ? inverse(view) : null;
  if (!back) return [];
  const zoom = Math.hypot(view[0], view[1]);
  const upright = [back[0] * zoom, back[1] * zoom, back[2] * zoom, back[3] * zoom] as const;
  if (!upright.every(Number.isFinite)) return [];
  const inner = holds(target, selection) ? selection : holds(selection, target) ? target : null;
  return boxDistances(selection, target).map((line) => {
    const middle: Point = [(line.from[0] + line.to[0]) / 2, (line.from[1] + line.to[1]) / 2];
    const axis = line.from[1] === line.to[1] ? 0 : 1;
    const side = inner ? SIDES[2 * axis + (middle[axis] > (inner[axis] + inner[axis + 2]!) / 2 ? 1 : 0)]! : SIDES[4 + axis]!;
    return { from: line.from as Point, to: line.to as Point, label: `${Math.round((line.length / unitFactor) * 100) / 100} ${unit}`, side, transform: [...upright, ...middle] as Matrix };
  });
}

/** ♿️ What a screen reader hears about the lines to the layer `name`. */
export function measureSentence(lines: readonly MeasureLine[], name: string, words: MeasureWords): string {
  if (lines.length === 0) return words.none.replace("{name}", () => name);
  const distances = lines.map((line) => words.sides[SIDES.indexOf(line.side)]!.replace("{length}", () => line.label)).join(", ");
  return words.distance.replace("{distances}", () => distances).replace("{name}", () => name);
}
