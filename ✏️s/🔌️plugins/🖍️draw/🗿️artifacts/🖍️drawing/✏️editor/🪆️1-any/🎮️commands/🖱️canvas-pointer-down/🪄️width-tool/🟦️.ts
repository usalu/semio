/** 🪄️ The width tool apart from the document; all points are layer coordinates. Twin of the Rust module. */
import { addWidthStop, locate, moveWidthStop, positionOn, resizeWidthStop, widthHandles, type WidthStop } from "../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🪄️width-profile/🟦️.ts";
import { editPath } from "../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/✏️editing/🟦️.ts";
import type { PathGeometrySegment as Segment } from "../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts";

type Point = [number, number];
export interface Contour { points: Point[]; closed: boolean }
export type WidthPart = "position" | "left" | "right";
export interface WidthHold { contour: number; index: number; part: WidthPart; stops: WidthStop[] }
const MAX_DEPTH = 12;

const span = (a: Point, b: Point) => Math.hypot(b[0] - a[0], b[1] - a[1]);
function toChord(p: Point, a: Point, b: Point): number {
  const x = b[0] - a[0], y = b[1] - a[1], square = x * x + y * y;
  const t = square > 0 ? Math.min(1, Math.max(0, ((p[0] - a[0]) * x + (p[1] - a[1]) * y) / square)) : 0;
  return span(p, [a[0] + x * t, a[1] + y * t]);
}

function refine([a, b, c, d]: [Point, Point, Point, Point], depth: number, tolerance: number, out: Point[]): void {
  if (depth >= MAX_DEPTH || Math.max(toChord(b, a, d), toChord(c, a, d)) <= tolerance) { out.push(d); return; }
  const mid = (p: Point, q: Point): Point => [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
  const ab = mid(a, b), bc = mid(b, c), cd = mid(c, d), abc = mid(ab, bc), bcd = mid(bc, cd), center = mid(abc, bcd);
  refine([a, ab, abc, center], depth + 1, tolerance, out);
  refine([center, bcd, cd, d], depth + 1, tolerance, out);
}

/** 📏️ One subpath within `tolerance` of its curves; a closed one does not repeat its first point. */
export function flattenContour(segments: readonly Segment[], tolerance: number): Contour {
  const slack = tolerance > 0 && Number.isFinite(tolerance) ? tolerance : 0.1;
  const contour: Contour = { points: [], closed: false };
  let pen: Point = [0, 0];
  const visit = (segment: Segment): void => {
    if (segment.kind === "close") { contour.closed = true; return; }
    if (segment.kind === "arc") { for (const part of editPath([{ kind: "move", to: pen }, segment], { kind: "convert", index: 1, target: "cubic" }).slice(1)) visit(part); return; }
    if (segment.kind === "move" || segment.kind === "line") contour.points.push(segment.to);
    else if (segment.kind === "quad") {
      const lift = (end: Point): Point => [end[0] + (segment.ctrl[0] - end[0]) * 2 / 3, end[1] + (segment.ctrl[1] - end[1]) * 2 / 3];
      refine([pen, lift(pen), lift(segment.to), segment.to], 0, slack, contour.points);
    } else refine([pen, segment.ctrl1, segment.ctrl2, segment.to], 0, slack, contour.points);
    pen = segment.to;
  };
  segments.forEach(visit);
  if (contour.closed && contour.points.length > 1 && span(contour.points[0]!, contour.points.at(-1)!) <= 1e-9) contour.points.pop();
  return contour;
}

/** 🎯️ The handle or the place on a contour under `point`, within `reach`. */
export function widthHold(contours: readonly Contour[], width: number, stops: readonly WidthStop[], point: Point, reach: number): WidthHold | null {
  let held: { distance: number; contour: number; index: number; part: WidthPart } | null = null as { distance: number; contour: number; index: number; part: WidthPart } | null;
  contours.forEach((shape, contour) => widthHandles(shape.points, shape.closed, width, stops).forEach((handles, index) => handles.forEach((handle, k) => {
    const distance = span(handle, point);
    if (distance <= reach && (!held || distance < held.distance)) held = { distance, contour, index, part: (["position", "left", "right"] as const)[k]! };
  })));
  if (held) return { contour: held.contour, index: held.index, part: held.part, stops: [...stops] };
  const near = contours.flatMap((shape, contour) => { const found = locate(shape.points, shape.closed, point); return found ? [{ contour, found }] : []; }).sort((a, b) => a.found.distance - b.found.distance)[0];
  if (!near || near.found.distance > reach) return null;
  const added = addWidthStop(stops, near.found.at);
  return added ? { contour: near.contour, index: added.index, part: near.found.side < 0 ? "left" : "right", stops: added.stops } : null;
}

const same = (a: readonly WidthStop[], b: readonly WidthStop[]) => a.length === b.length && a.every((stop, k) => stop.at === b[k]!.at && stop.left === b[k]!.left && stop.right === b[k]!.right);

/** ↔️ The stops the drag writes, or `null` while they equal the authored ones. */
export function widthDrag(contours: readonly Contour[], width: number, hold: WidthHold, authored: readonly WidthStop[], point: Point, moved: boolean, singleSide: boolean): WidthStop[] | null {
  const changed = (stops: WidthStop[]) => (same(stops, authored) ? null : stops);
  const shape = contours[hold.contour], stop = hold.stops[hold.index];
  if (!shape || !stop) return null;
  if (!moved || !point.every(Number.isFinite)) return changed([...hold.stops]);
  if (hold.part === "position") {
    const found = locate(shape.points, shape.closed, point);
    return found ? changed(moveWidthStop(hold.stops, hold.index, found.at)) : null;
  }
  const anchor = positionOn(shape.points, shape.closed, stop.at);
  if (!anchor || !(width > 0)) return null;
  const factor = Math.abs(anchor.direction[0] * (point[1] - anchor.point[1]) - anchor.direction[1] * (point[0] - anchor.point[0])) / (width / 2);
  return changed(resizeWidthStop(hold.stops, hold.index, !singleSide || hold.part === "left" ? factor : stop.left, !singleSide || hold.part === "right" ? factor : stop.right));
}

/** ⏱️ The grab preparation: one subpath flattened per turn. */
export class WidthPreparation {
  private readonly subpaths: Segment[][] = [];
  private readonly contours: Contour[] = [];
  private readonly tolerance: number;
  constructor(segments: readonly Segment[], tolerance: number) {
    this.tolerance = tolerance;
    for (const segment of segments) {
      if (segment.kind === "move") this.subpaths.push([]);
      this.subpaths.at(-1)?.push(segment);
    }
  }
  advance(): boolean {
    const next = this.subpaths[this.contours.length];
    if (next) this.contours.push(flattenContour(next, this.tolerance));
    return this.contours.length === this.subpaths.length;
  }
  progress(): [number, number] { return [this.contours.length, this.subpaths.length]; }
  finish(): Contour[] { return this.contours; }
}
