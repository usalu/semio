/** 📏️ Ruler ticks, grid spacing, guide picking and the guide drag, in screen and document space; the twin of `🦀️.rs`. */

import { guideCoordinate, type Guide, type GuideAxis, type createSnapper, type SnapPoint } from "../🧲️snapping/🟦️.ts";

export const RULER_SIZE = 20;
export const RULER_LABEL_SPACING = 64;
export const GUIDE_GRAB_DISTANCE = 4;
export const GRID_MINIMUM_SPACING = 4;
export const LINE_LIMIT = 2048;

export type GuideDrag = Readonly<{ index: number | null; axis: GuideAxis; position: number }>;
export type GuideEdit = Readonly<{ action: "addGuide"; axis: GuideAxis; position: number } | { action: "moveGuide"; index: number; position: number } | { action: "removeGuide"; index: number }>;

/** 🔢️ The smallest of 1, 2 or 5 times a power of ten that keeps labelled ticks `RULER_LABEL_SPACING` apart. */
export function rulerStep(zoom: number): number {
  const least = RULER_LABEL_SPACING / Math.max(zoom, Number.EPSILON);
  const decade = 10 ** Math.floor(Math.log10(Math.max(least, 1)));
  return [1, 2, 5, 10].map((factor) => factor * decade).find((step) => step >= least) ?? 10 * decade;
}

/** ✂️ How many minor intervals one labelled interval splits into. */
export function rulerMinorCount(step: number): number {
  const lead = step / 10 ** Math.floor(Math.log10(step));
  return Math.abs(lead - 2) < 1e-9 ? 4 : 5;
}

/** 🕸️ The grid distance actually drawn at a zoom. */
export function gridStep(spacing: number, zoom: number): number {
  let step = Math.max(spacing, 1);
  while (step * Math.max(zoom, Number.EPSILON) < GRID_MINIMUM_SPACING) step *= 2;
  return step;
}

/** 📍️ The multiples of `step` inside `[low, high]`. */
export function linePositions(low: number, high: number, step: number): number[] {
  if (!(step > 0 && Number.isFinite(low) && Number.isFinite(high))) return [];
  const first = Math.ceil(low / step);
  const positions: number[] = [];
  for (let index = 0; index < LINE_LIMIT; index += 1) {
    const position = (first + index) * step;
    if (position > high) break;
    positions.push(position + 0);
  }
  return positions;
}

/** 📏️ The guide axis a ruler strip creates. */
export function rulerAxisAt(screen: SnapPoint): GuideAxis | null {
  const left = screen[0] < RULER_SIZE;
  const top = screen[1] < RULER_SIZE;
  return left === top ? null : top ? "horizontal" : "vertical";
}

/** 🎯️ The guide nearest to a document point within grabbing distance, the later one winning a tie. */
export function guideAt(guides: readonly Guide[], point: SnapPoint, zoom: number): number | null {
  const reach = GUIDE_GRAB_DISTANCE / Math.max(zoom, Number.EPSILON);
  let best: number | null = null;
  let nearest = Infinity;
  guides.forEach((guide, index) => {
    const distance = Math.abs(point[guideCoordinate(guide.axis)] - guide.position);
    if (distance <= reach && distance <= nearest) {
      nearest = distance;
      best = index;
    }
  });
  return best;
}

/** 🧲️ Follows the pointer: snaps, and lands on a whole pixel where nothing catches it. */
export function followGuide(drag: GuideDrag, point: SnapPoint, snapper: ReturnType<typeof createSnapper>): GuideDrag {
  const coordinate = guideCoordinate(drag.axis);
  return { ...drag, position: snapper.resolve(point).lines[coordinate] ?? Math.round(point[coordinate]) + 0 };
}

/** 🏁️ Ends a drag at a screen point: back on its ruler removes the guide, elsewhere it is added or moved. */
export function releaseGuide(drag: GuideDrag, screen: SnapPoint, rulers: boolean): GuideEdit | null {
  const home = rulers && screen[guideCoordinate(drag.axis)] < RULER_SIZE;
  if (drag.index !== null) return home ? { action: "removeGuide", index: drag.index } : { action: "moveGuide", index: drag.index, position: drag.position };
  return home ? null : { action: "addGuide", axis: drag.axis, position: drag.position };
}
