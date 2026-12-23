/** 📏️ Manual guides: axis `0` is a vertical line at `x`, axis `1` a horizontal line at `y`. */
import { extendSnapIndexLines, type SnapIndex } from "../🧲️snapping/🟦️.ts";

/** 🖱️ How close in screen pixels a press must be to grab a guide. */
export const GUIDE_GRAB_PX = 4;
/** 🌐️ The largest distance from the origin a guide may have. */
export const GUIDE_POSITION_MAXIMUM = 10_000_000;

export type GuideLine = { readonly axis: 0 | 1; readonly position: number; readonly locked: boolean };

/** 📍️ The position a drag gives a guide, on whole units while `whole`. */
export function guidePosition(axis: 0 | 1, world: readonly [number, number], whole: boolean): number | null {
  const value = whole ? Math.floor(world[axis] + 0.5) : world[axis];
  return Number.isFinite(value) ? Math.min(Math.max(value, -GUIDE_POSITION_MAXIMUM), GUIDE_POSITION_MAXIMUM) : null;
}

/** 🎯️ The unlocked guide nearest a press, the later one on a tie. */
export function guideHit(guides: readonly GuideLine[], point: readonly [number, number], zoom: number): number | null {
  let best: number | null = null, distance = GUIDE_GRAB_PX / Math.max(zoom, 1e-6);
  for (let index = guides.length - 1; index >= 0; index--) {
    const guide = guides[index]!, next = Math.abs(point[guide.axis] - guide.position);
    if (guide.locked || !(next <= distance) || (best !== null && next === distance)) continue;
    best = index;
    distance = next;
  }
  return best;
}

/** 🧲️ Indexes the guides as candidate lines spanning the region `[x0, y0, x1, y1]`. */
export function guideSnapIndex(guides: readonly GuideLine[], [x0, y0, x1, y1]: readonly [number, number, number, number]): SnapIndex {
  const lines = (axis: 0 | 1, low: number, high: number) => guides.filter(guide => guide.axis === axis).map((guide): [number, number, number] => [guide.position, low, high]);
  const index: SnapIndex = { runs: [] };
  extendSnapIndexLines(index, [lines(0, y0, y1), lines(1, x0, x1)]);
  return index;
}
