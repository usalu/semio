/** 🎚️ The planner of `edit-width-profile`; twin of the Rust command. */
import { addWidthStop, moveWidthStop, removeWidthStop, resizeWidthStop, type WidthStop } from "../../../🧬️schema/🧮️geometry/🪄️width-profile/🟦️.ts";

export interface WidthEdit { kind: string; index?: number; at?: number; left?: number; right?: number }

/** ➗️ The middle of the widest gap between the ends and the stops. */
export function widestGap(stops: readonly WidthStop[]): number {
  if (!stops.length) return 0.5;
  const marks = [0, ...stops.map(stop => stop.at), 1];
  return marks.slice(1).reduce((best, to, k) => (to - marks[k]! > best.widest ? { widest: to - marks[k]!, middle: (to + marks[k]!) / 2 } : best), { widest: 0, middle: 0.5 }).middle;
}

/** 🧮️ The stops after one edit; an empty answer means no profile. */
export function planWidthEdit(stops: readonly WidthStop[], { kind, index, at, left, right }: WidthEdit): WidthStop[] {
  if ([at, left, right].some(value => value !== undefined && !Number.isFinite(value))) throw new Error("drawing.input.width-profile");
  const held = (): number => { if (index === undefined || !stops[index]) throw new Error("drawing.stroke.width-stop-missing"); return index; };
  switch (kind) {
    case "add": { const added = addWidthStop(stops, at ?? widestGap(stops)); if (!added) throw new Error("drawing.document.width-profiles-hold-1-to-64-stops"); return added.stops; }
    case "move": { const k = held(); if (at === undefined) throw new Error("drawing.input.width-profile"); return moveWidthStop(stops, k, at); }
    case "resize": { const k = held(); return resizeWidthStop(stops, k, left ?? stops[k]!.left, right ?? stops[k]!.right); }
    case "remove": return removeWidthStop(stops, held());
    case "reset": return [];
    default: throw new Error("drawing.input.width-profile");
  }
}
