/** 🩻️ The outline view of the canvas: every visible layer as a hairline of constant screen width, and picking by the distance to that line only. Paint, opacity, effects and masks are not read. Twin of `🦀️.rs`. */
import type { PathGeometrySegment } from "../../🟦️.ts";
import { PathHitCursor } from "../🎯️picking/🟦️.ts";
import { arcGeometry, type Matrix } from "../🟦️.ts";

export const OUTLINE_WIDTH_PX = 1;

export type OutlineSource = { readonly id: string; readonly transform: Matrix; readonly segments: readonly PathGeometrySegment[]; readonly image: readonly [number, number] | null; readonly visible: boolean };
export type OutlineNode = { readonly id: string; readonly transform: Matrix; readonly segments: readonly PathGeometrySegment[] };

/** 🗺️ An image of `[width, height]` as its box with both diagonals. */
export function imageOutline([width, height]: readonly [number, number]): PathGeometrySegment[] {
  return [
    { kind: "move", to: [0, 0] }, { kind: "line", to: [width, 0] }, { kind: "line", to: [width, height] }, { kind: "line", to: [0, height] }, { kind: "close" },
    { kind: "move", to: [0, 0] }, { kind: "line", to: [width, height] }, { kind: "move", to: [width, 0] }, { kind: "line", to: [0, height] },
  ];
}

/** 🦴️ The outline of one node, `null` for a hidden or empty one. */
export function outlineNode(source: OutlineSource): OutlineNode | null {
  if (!source.visible) return null;
  const segments = source.image ? imageOutline(source.image) : source.segments;
  return segments.length ? { id: source.id, transform: source.transform, segments } : null;
}

/** 🎯️ The topmost outline whose line passes within `tolerance` world units of `point`, as a resumable job over nodes in paint order. Dropping it cancels it. */
export class OutlinePick {
  remaining: number;
  found: number | null = null;
  private cursor: PathHitCursor | null = null;
  private readonly point: [number, number];
  private readonly tolerance: number;
  constructor(point: [number, number], tolerance: number, nodes: number) {
    this.point = point;
    this.tolerance = tolerance;
    this.remaining = nodes;
  }
  /** ⏭️ At most `maximum` flattening steps over the same `nodes`; `true` once the answer is known. */
  advance(nodes: readonly OutlineNode[], maximum: number): boolean {
    for (let step = 0; step < Math.max(1, maximum) && this.found === null && this.remaining > 0; step++) {
      const node = nodes[this.remaining - 1];
      if (!node) { this.remaining -= 1; continue; }
      this.cursor ??= new PathHitCursor(this.point, node.transform, this.tolerance, Math.max(1e-6, this.tolerance / 16));
      if (this.cursor.step(node.segments)) {
        if (this.cursor.contains(false, true, false)) this.found = this.remaining - 1;
        else this.remaining -= 1;
        this.cursor = null;
      }
    }
    return this.found !== null || this.remaining === 0;
  }
}

const OUTLINE_CURVE_PIECES = 32;
type Spot = [number, number];

function segmentTouches(polygon: readonly (readonly [number, number])[], from: Spot, to: Spot): boolean {
  const side = (a: readonly [number, number], b: readonly [number, number], p: readonly [number, number]) => (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
  let inside = false;
  for (let index = 0; index < polygon.length; index++) {
    const a = polygon[index]!, b = polygon[(index + 1) % polygon.length]!;
    if (side(a, b, from) * side(a, b, to) < 0 && side(from, to, a) * side(from, to, b) < 0) return true;
    if (a[1] > from[1] !== b[1] > from[1] && from[0] < a[0] + ((b[0] - a[0]) * (from[1] - a[1])) / (b[1] - a[1])) inside = !inside;
  }
  return inside;
}

/** 🔎️ Whether the line of one layer touches or lies inside a polygon (the rectangle and lasso selections of the outline view), one segment per {@link OutlineProbe.advance}. A point press uses {@link OutlinePick}. */
export class OutlineProbe {
  private next = 0;
  private current: Spot = [0, 0];
  private start: Spot = [0, 0];
  private readonly polygon: readonly (readonly [number, number])[];
  constructor(polygon: readonly (readonly [number, number])[]) {
    this.polygon = polygon;
  }
  /** ⏭️ `null` while undecided. */
  advance([a, b, c, d, e, f]: Matrix, segments: readonly PathGeometrySegment[]): boolean | null {
    const segment = segments[this.next];
    if (!segment) return false;
    this.next += 1;
    const from = this.current;
    const world = ([x, y]: Spot): Spot => [a * x + c * y + e, b * x + d * y + f];
    const piece = (to: Spot): boolean => {
      const start = this.current;
      this.current = to;
      return segmentTouches(this.polygon, world(start), world(to));
    };
    const curve = (at: (t: number) => Spot): boolean => {
      for (let index = 1; index <= OUTLINE_CURVE_PIECES; index++) if (piece(at(index / OUTLINE_CURVE_PIECES))) return true;
      return false;
    };
    const mix = (weights: readonly number[], points: readonly Spot[]): Spot => [0, 1].map((axis) => points.reduce((sum, point, index) => sum + weights[index]! * point[axis]!, 0)) as Spot;
    let hit = false;
    if (segment.kind === "move") this.current = this.start = segment.to;
    else if (segment.kind === "line") hit = piece(segment.to);
    else if (segment.kind === "close") hit = piece(this.start);
    else if (segment.kind === "quad") hit = curve((t) => mix([(1 - t) ** 2, 2 * (1 - t) * t, t * t], [from, segment.ctrl, segment.to]));
    else if (segment.kind === "cubic") hit = curve((t) => mix([(1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t * t, t ** 3], [from, segment.ctrl1, segment.ctrl2, segment.to]));
    else {
      const arc = arcGeometry(from, [Math.abs(segment.rx), Math.abs(segment.ry)], segment.rotation, segment.largeArc, segment.sweep, segment.to);
      if (!arc) hit = piece(segment.to);
      else {
        const cos = Math.cos(arc.rotation), sin = Math.sin(arc.rotation);
        hit = curve((t) => {
          const x = arc.radii[0]! * Math.cos(arc.start + arc.sweep * t), y = arc.radii[1]! * Math.sin(arc.start + arc.sweep * t);
          return [arc.center[0]! + cos * x - sin * y, arc.center[1]! + sin * x + cos * y];
        });
      }
    }
    return hit ? true : null;
  }
}
