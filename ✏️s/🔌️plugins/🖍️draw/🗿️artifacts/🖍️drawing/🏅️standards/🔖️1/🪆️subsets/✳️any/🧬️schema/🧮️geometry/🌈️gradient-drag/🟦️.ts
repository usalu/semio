/** 🌈️ The gradient tool: one drag over a layer gives its gradient fill in layer coordinates; twin of the Rust module. */
import { editFill } from "../../🎨️fill/🟦️.ts";
import type { Fill, Stop } from "../../🎨️fill/🖌️paint-model/🟦️.ts";
import { constrainAngle } from "../🖊️pen/🟦️.ts";

type Point = [number, number];
type Matrix = readonly [number, number, number, number, number, number];
export type GradientKind = "linear" | "radial";

const MINIMUM_LENGTH = 1e-6;
const placed = ([a, b, c, d, e, f]: Matrix, [x, y]: Point): Point => [a * x + c * y + e, b * x + d * y + f];
const invert = ([a, b, c, d, e, f]: Matrix): Matrix | null => {
  const det = a * d - b * c;
  if (det === 0 || !Number.isFinite(det)) return null;
  const output: Matrix = [d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det];
  return output.every(Number.isFinite) ? output : null;
};
const stopsOf = (fill: Fill | null): Stop[] => (fill && "stops" in fill ? fill.stops : []);

/** 🌈️ The fill a drag from `start` to `end` (world) gives a layer placed by `matrix`; `null` when there is none. */
export function drawnGradient(source: Fill | null, kind: GradientKind, matrix: Matrix, start: Point, end: Point, constrained: boolean): Fill | null {
  if (![...start, ...end].every(Number.isFinite) || Math.hypot(end[0] - start[0], end[1] - start[1]) < MINIMUM_LENGTH) return null;
  const local = invert(matrix);
  if (!local) return null;
  const from = placed(local, start), to = placed(local, constrained ? constrainAngle(start, end) : end);
  const radius = Math.hypot(to[0] - from[0], to[1] - from[1]);
  if (![...from, ...to].every(Number.isFinite) || !(radius > 0 && Number.isFinite(radius))) return null;
  let stops = stopsOf(source);
  if (stops.length === 0) {
    try { stops = stopsOf(editFill(source, { kind: "type", value: "linearGradient" })); } catch { return null; }
  }
  const next: Fill = kind === "linear" ? { kind: "linearGradient", x1: from[0], y1: from[1], x2: to[0], y2: to[1], stops } : { kind: "radialGradient", cx: from[0], cy: from[1], r: radius, stops };
  return JSON.stringify(next) === JSON.stringify(source) ? null : next;
}
