/** 📍️ Where a silhouette gate is worst: the boundary cell of the drawing or of the body that lies farthest from the outline of the other, on the masks of a measured view. The gates report the distance; this names the place to repair.
 *
 * The masks are those of the measurement (filled shapes and pen strokes against the projected body, enclosed pockets both agree on filled); the raster is the measured cell, coarsened to at most {@link WORST_POINT_CELLS} cells across a large object, so the place is exact to one cell.
 *
 * @see ../🧊️volumes/🌓️silhouette/🟦️.ts — the measurement
 * @see ../../../🧪️tests/📍️silhouette-worst-point/🥒️.feature — the scenarios
 */
import type { Text } from "../../../🧬️schema/🟦️.ts";
import { Mask, agreedPockets, boundaryOf, distanceField, type Measured, type Viewpoint } from "../🧊️volumes/🌓️silhouette/🟦️.ts";

/** 🧮️ The most cells across the long side of the raster the place is searched on. */
export const WORST_POINT_CELLS = 3000;

/** 🎯️ The place in the metres of the view (x to the right, y up), its distance to the other outline and which of the two has the outline there. */
export type WorstPoint = { readonly xM: number; readonly yM: number; readonly distanceM: number; readonly side: "drawing" | "body" };

/** 🔎️ The worst point of a measured view, `null` when either the drawing or the body is empty; `featureM` bounds the pockets that are no outline, as the measurement does. */
export function worstPointOf(measured: Pick<Measured, "filled" | "outlines" | "reference" | "visible" | "section" | "box" | "cell">, featureM?: number): WorstPoint | null {
  const { box } = measured;
  const cell = Math.max(measured.cell, Math.max(box.maxX - box.minX, box.maxY - box.minY) / WORST_POINT_CELLS);
  const drawing = new Mask(box, cell);
  for (const group of measured.filled) drawing.fill(group);
  drawing.sealRings(measured.filled);
  const ink = new Mask(box, cell);
  for (const group of measured.outlines) ink.fill(group);
  const body = new Mask(box, cell);
  for (const group of measured.reference) body.fill(group, true);
  body.seal();
  if (measured.section) {
    const upper = new Mask(box, cell);
    for (const group of measured.visible) upper.fill(group, true);
    upper.seal();
    for (let k = 0; k < body.cells.length; k++) body.cells[k]! |= upper.cells[k]!;
  }
  const { width, height } = drawing;
  for (let k = 0; k < drawing.cells.length; k++) drawing.cells[k]! |= ink.cells[k]!;
  const [a, b] = agreedPockets(drawing.cells, body.cells, width, height, Math.max(1, Math.round(featureM === undefined ? 64 : ((4 * featureM) / cell) ** 2)));
  const rims = { drawing: boundaryOf(a, width, height), body: boundaryOf(b, width, height) };
  let worst: { k: number; d2: number; side: WorstPoint["side"] } | null = null;
  for (const side of ["drawing", "body"] as const) {
    const to = rims[side === "drawing" ? "body" : "drawing"];
    if (!to.includes(1)) return null;
    const field = distanceField(to, width, height);
    for (let k = 0; k < field.length; k++) if (rims[side][k] && (worst === null || field[k]! > worst.d2)) worst = { k, d2: field[k]!, side };
  }
  return worst === null ? null : { xM: box.minX + ((worst.k % width) + 0.5) * cell, yM: box.minY + (Math.floor(worst.k / width) + 0.5) * cell, distanceM: Math.sqrt(worst.d2) * cell, side: worst.side };
}

/** 🗣️ One sentence about the worst point of a view, in both languages. */
export function worstPointText(view: Viewpoint, point: WorstPoint): Text {
  const at = `x ${point.xM.toFixed(3)} m, y ${point.yM.toFixed(3)} m`;
  const distance = `${point.distanceM.toFixed(3)} m`;
  return {
    en: `Worst point of the ${view}: ${at}, ${distance} from the other outline (an outline of the ${point.side} alone).`,
    de: `Schlechtester Punkt in der Ansicht ${view}: ${at}, ${distance} vom anderen Umriss (ein Umriss ${point.side === "body" ? "nur des Körpers" : "nur der Zeichnung"}).`,
  };
}
