/** 🖊️ Pen drafting geometry: 45° constraint, handle pulling, anchor chains as path segments and continuing an open path. */
import { type PathGeometrySegment } from "../../🟦️.ts";
import { editPath } from "../✏️editing/🟦️.ts";
import { arcGeometry, arcPoint } from "../🟦️.ts";

type Point = [number, number];
export interface PenAnchor { readonly point: Point; readonly incoming: Point; readonly outgoing: Point; }
export type PenPull = "place" | "close" | "continue";

const same = (a: Point, b: Point): boolean => a[0] === b[0] && a[1] === b[1];

/** ◽️ An anchor without handles. */
export const penCorner = (point: Point): PenAnchor => ({ point, incoming: point, outgoing: point });

/** 📐️ `to` turned about `origin` onto the nearest multiple of 45°, keeping its distance. */
export function constrainAngle(origin: Point, to: Point): Point {
  const dx = to[0] - origin[0], dy = to[1] - origin[1], step = Math.PI / 4;
  const angle = Math.floor(Math.atan2(dy, dx) / step + 0.5) * step, length = Math.hypot(dx, dy);
  return [origin[0] + length * Math.cos(angle), origin[1] + length * Math.sin(angle)];
}

/** 🤏️ The anchor after its handle is dragged to `pointer`: mirrored unless `broken`. */
export function pullHandles(anchor: PenAnchor, pointer: Point, pull: PenPull, broken: boolean): PenAnchor {
  const mirrored: Point = [2 * anchor.point[0] - pointer[0], 2 * anchor.point[1] - pointer[1]];
  if (pull === "place") return { ...anchor, outgoing: pointer, incoming: broken ? anchor.incoming : mirrored };
  if (pull === "close") return { ...anchor, incoming: mirrored, outgoing: broken ? anchor.outgoing : pointer };
  return { ...anchor, outgoing: pointer };
}

/** 〰️ The segment from `from` to `to`: a line when neither side has a handle, else a cubic. */
export function penSegment(from: PenAnchor, to: PenAnchor): PathGeometrySegment {
  return same(from.outgoing, from.point) && same(to.incoming, to.point)
    ? { kind: "line", to: to.point }
    : { kind: "cubic", ctrl1: from.outgoing, ctrl2: to.incoming, to: to.point };
}

/** 🧵️ The path a chain of anchors draws; `closed` returns to the first anchor and closes the contour. */
export function penSegments(anchors: readonly PenAnchor[], closed: boolean): PathGeometrySegment[] {
  const first = anchors[0];
  if (!first) return [];
  const segments: PathGeometrySegment[] = [{ kind: "move", to: first.point }];
  for (let index = 1; index < anchors.length; index++) segments.push(penSegment(anchors[index - 1]!, anchors[index]!));
  if (closed) segments.push(penSegment(anchors[anchors.length - 1]!, first), { kind: "close" });
  return segments;
}

/** 🔚️ The start and end of a path the pen can continue: exactly one open contour with at least one drawn segment. */
export function openPathEnds(segments: readonly PathGeometrySegment[]): [Point, Point] | null {
  const first = segments[0];
  if (first?.kind !== "move" || segments.length < 2) return null;
  let end: Point | null = null;
  for (const segment of segments.slice(1)) {
    if (segment.kind === "move" || segment.kind === "close") return null;
    end = segment.to;
  }
  return end && [first.to, end];
}

/** ➕️ An open path grown by `anchors` (path-local; the first one is the endpoint drafting started on). */
export function continuePath(source: readonly PathGeometrySegment[], fromStart: boolean, anchors: readonly PenAnchor[], closed: boolean): PathGeometrySegment[] {
  if (!openPathEnds(source) || anchors.length < 2) throw new Error("drawing.path.continue-single");
  const segments = fromStart ? editPath(source, { kind: "reverse" }) : [...source];
  const [start, end] = openPathEnds(segments)!;
  const chain = [...anchors];
  const head = chain[0]!;
  chain[0] = { point: end, incoming: end, outgoing: [head.outgoing[0] + end[0] - head.point[0], head.outgoing[1] + end[1] - head.point[1]] };
  if (closed) {
    const tail = chain[chain.length - 1]!;
    chain[chain.length - 1] = { point: start, incoming: [tail.incoming[0] + start[0] - tail.point[0], tail.incoming[1] + start[1] - tail.point[1]], outgoing: start };
  }
  for (let index = 1; index < chain.length; index++) segments.push(penSegment(chain[index - 1]!, chain[index]!));
  if (closed) segments.push({ kind: "close" });
  return segments;
}

/** 🎯️ The part of a drawn path under the pen: the anchor ending segment `index`, or parameter `t` of segment `index`. */
export type PenTarget = { kind: "anchor"; index: number; at: Point } | { kind: "segment"; index: number; t: number; at: Point };

const distance = (a: Point, b: Point): number => Math.hypot(a[0] - b[0], a[1] - b[1]);
const endPoint = (segment: PathGeometrySegment | undefined): Point | null => (!segment || segment.kind === "close" ? null : segment.to);

type Box = [number, number, number, number];
const BLOCK = 64;
const placed = (m: readonly number[], p: Point): Point => [m[0]! * p[0] + m[2]! * p[1] + m[4]!, m[1]! * p[0] + m[3]! * p[1] + m[5]!];

/** 📍️ The point at `t` of the edge `segment` draws from `from`; a `close` segment draws the line to `to`. */
function edgePoint(from: Point, segment: PathGeometrySegment, to: Point, t: number): Point {
  const mix = (a: Point, b: Point): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
  if (segment.kind === "quad") return mix(mix(from, segment.ctrl), mix(segment.ctrl, to));
  if (segment.kind === "cubic") {
    const middle = mix(segment.ctrl1, segment.ctrl2);
    return mix(mix(mix(from, segment.ctrl1), middle), mix(middle, mix(segment.ctrl2, to)));
  }
  if (segment.kind === "arc") {
    const arc = arcGeometry(from, [segment.rx, segment.ry], segment.rotation, segment.largeArc, segment.sweep, to);
    if (arc) return arcPoint(arc, t);
  }
  return mix(from, to);
}

function nearestParameter(at: (t: number) => Point, point: Point): { t: number; at: Point } {
  const away = (t: number) => distance(at(t), point);
  let coarse = 0;
  for (let step = 1; step <= 64; step++) if (away(step / 64) < away(coarse)) coarse = step / 64;
  let low = Math.max(coarse - 1 / 64, 0), high = Math.min(coarse + 1 / 64, 1);
  for (let step = 0; step < 48; step++) {
    const third = (high - low) / 3;
    if (away(low + third) <= away(high - third)) high -= third;
    else low += third;
  }
  const t = (low + high) / 2;
  return { t, at: at(t) };
}

const grown = (box: Box, [x, y]: Point): Box => [Math.min(box[0], x), Math.min(box[1], y), Math.max(box[2], x), Math.max(box[3], y)];
const reaches = ([x0, y0, x1, y1]: Box, [x, y]: Point, tolerance: number): boolean => x >= x0 - tolerance && x <= x1 + tolerance && y >= y0 - tolerance && y <= y1 + tolerance;

interface PenEntry { readonly bounds: Box; readonly path: number; readonly index: number; readonly from: Point; readonly to: Point; }

/** 🗺️ Any number of paths in one lookup: segments are added one at a time and a query tests one box per block first. */
export class PenIndex {
  private readonly paths: { matrix: readonly number[]; segments: PathGeometrySegment[]; start: Point; cursor: Point }[] = [];
  private readonly entries: PenEntry[] = [];
  private readonly blocks: Box[] = [];

  /** 🌱️ Starts the next path, placed in the world by `matrix`; answers its ordinal. */
  openPath(matrix: readonly number[] = [1, 0, 0, 1, 0, 0]): number {
    return this.paths.push({ matrix, segments: [], start: [0, 0], cursor: [0, 0] }) - 1;
  }

  /** ➕️ Indexes the next segment of the last opened path. */
  push(segment: PathGeometrySegment): void {
    const path = this.paths.length - 1, owner = this.paths[path];
    if (!owner) return;
    const index = owner.segments.push(segment) - 1;
    if (segment.kind === "move") owner.start = segment.to;
    const from = segment.kind === "move" ? segment.to : owner.cursor;
    const to = segment.kind === "close" ? owner.start : segment.to;
    owner.cursor = to;
    const hull: Point[] = [from, to];
    if (segment.kind === "quad") hull.push(segment.ctrl);
    if (segment.kind === "cubic") hull.push(segment.ctrl1, segment.ctrl2);
    if (segment.kind === "arc") {
      const arc = arcGeometry(from, [segment.rx, segment.ry], segment.rotation, segment.largeArc, segment.sweep, to);
      if (arc) {
        const radius = Math.max(arc.radii[0], arc.radii[1]);
        for (const side of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) hull.push([arc.center[0] + side[0]! * radius, arc.center[1] + side[1]! * radius]);
      }
    }
    const bounds = hull.map((point) => placed(owner.matrix, point)).reduce<Box>(grown, [Infinity, Infinity, -Infinity, -Infinity]);
    const block = this.entries.length % BLOCK === 0 ? undefined : this.blocks.pop();
    this.blocks.push(block ? grown(grown(block, [bounds[0], bounds[1]]), [bounds[2], bounds[3]]) : bounds);
    this.entries.push({ bounds, path, index, from, to });
  }

  private near(point: Point, tolerance: number): PenEntry[] {
    return this.blocks.flatMap((block, at) => reaches(block, point, tolerance) ? this.entries.slice(at * BLOCK, (at + 1) * BLOCK).filter((entry) => reaches(entry.bounds, point, tolerance)) : []);
  }

  /** 🔎️ The anchor within `tolerance` of `point`, else the nearest edge within it, with its path. */
  nearest(point: Point, tolerance: number): { path: number; target: PenTarget } | null {
    let best: { path: number; target: PenTarget } | null = null, nearest = Infinity;
    const near = this.near(point, tolerance);
    for (const entry of near) {
      const owner = this.paths[entry.path]!;
      const at = placed(owner.matrix, entry.to), away = distance(at, point);
      if (owner.segments[entry.index]!.kind !== "close" && away <= tolerance && away < nearest) [best, nearest] = [{ path: entry.path, target: { kind: "anchor", index: entry.index, at } }, away];
    }
    if (best) return best;
    for (const entry of near) {
      const owner = this.paths[entry.path]!, segment = owner.segments[entry.index]!;
      if (segment.kind === "move" || (segment.kind === "close" && same(entry.from, entry.to))) continue;
      const found = nearestParameter((t) => placed(owner.matrix, edgePoint(entry.from, segment, entry.to, t)), point);
      const away = distance(found.at, point);
      if (away <= tolerance && found.t > 0 && found.t < 1 && away < nearest) [best, nearest] = [{ path: entry.path, target: { kind: "segment", index: entry.index, ...found } }, away];
    }
    return best;
  }
}

/** 🔎️ The anchor or edge of one path under `point`. */
export function penTarget(segments: readonly PathGeometrySegment[], point: Point, tolerance: number): PenTarget | null {
  const index = new PenIndex();
  index.openPath();
  for (const segment of segments) index.push(segment);
  return index.nearest(point, tolerance)?.target ?? null;
}

/** ✂️ Splits the implicit edge of the `close` segment at `index`: a line to the split point goes before it. */
function splitClose(segments: readonly PathGeometrySegment[], index: number, t: number): PathGeometrySegment[] | null {
  const from = endPoint(segments[index - 1]);
  const move = segments.slice(0, index).reverse().find((segment) => segment.kind === "move");
  if (!from || move?.kind !== "move") return null;
  const to: Point = [from[0] + (move.to[0] - from[0]) * t, from[1] + (move.to[1] - from[1]) * t];
  return [...segments.slice(0, index), { kind: "line", to }, ...segments.slice(index)];
}

/** 🔁️ The segments entering and leaving the anchor at `index` within its contour. */
function neighbours(segments: readonly PathGeometrySegment[], index: number): [number | null, number | null] {
  let start = index;
  while (start > 0 && segments[start]!.kind !== "move") start--;
  let end = start + 1;
  while (end < segments.length && segments[end]!.kind !== "move") end++;
  const closed = segments[end - 1]!.kind === "close";
  const last = closed ? Math.max(end - 2, 0) : end - 1;
  const returns = closed && last > start && same(endPoint(segments[last])!, endPoint(segments[start])!);
  return [index > start ? index : returns ? last : null, index < last ? index + 1 : returns && index === last ? start + 1 : null];
}

function anchorEdit(segments: readonly PathGeometrySegment[], index: number, convert: boolean): PathGeometrySegment[] | null {
  const anchor = endPoint(segments[index]);
  if (!anchor) return null;
  const [incoming, outgoing] = neighbours(segments, index);
  if (!convert) {
    const indices = segments[index]!.kind === "move" && incoming !== null ? [index, incoming] : [index];
    const edited = editPath(segments, { kind: "deletePoints", points: indices.map((index) => ({ index, point: "anchor" as const })) });
    return edited.length > 1 ? edited : null;
  }
  const bent = (at: number | null, side: "ctrl1" | "ctrl2") => {
    const segment = at === null ? undefined : segments[at];
    return segment?.kind === "cubic" ? !same(segment[side], anchor) : segment?.kind === "quad" && !same(segment.ctrl, anchor);
  };
  const source = [...segments];
  const corner = bent(incoming, "ctrl2") || bent(outgoing, "ctrl1");
  if (!corner) {
    const third = (other: Point): Point => [anchor[0] + (other[0] - anchor[0]) / 3, anchor[1] + (other[1] - anchor[1]) / 3];
    const previous = incoming === null ? null : endPoint(segments[incoming - 1]);
    const next = outgoing === null ? null : endPoint(segments[outgoing]);
    const before = incoming === null ? undefined : source[incoming];
    if (previous && before?.kind === "cubic") source[incoming!] = { ...before, ctrl2: third(previous) };
    const after = outgoing === null ? undefined : source[outgoing];
    if (next && after?.kind === "cubic") source[outgoing!] = { ...after, ctrl1: third(next) };
  }
  return editPath(source, { kind: "node", index, mode: corner ? "corner" : "smooth" });
}

/** ✒️ What a pen press on `target` does: a segment gains an anchor, an anchor is removed or converted. */
export function penPathEdit(segments: readonly PathGeometrySegment[], target: PenTarget, convert: boolean): PathGeometrySegment[] | null {
  if (target.kind !== "segment") return anchorEdit(segments, target.index, convert);
  return segments[target.index]?.kind === "close" ? splitClose(segments, target.index, target.t) : editPath(segments, { kind: "split", index: target.index, t: target.t });
}
