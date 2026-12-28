/** 📐️ The plane geometry of a house layout: areas, containment and overlap of room outlines through the owned polygon union, the widest inscribed circle, the walkable width between openings and door swing sectors.
 *
 * THE REFERENCE is shapely (see `🧪️tests/🏠️house-layout/🐍️.py`).
 *
 * @see ../🟦️.ts — the layout rules
 * @see ../../../../🔺️polygon/🟦️.ts — `unionPolygons`, `ringArea`
 */
import type { Vector2 } from "../../../../../🧬️schema/🟦️.ts";
import type { Point } from "../../../../🔗️contracts/🟦️.ts";
import { ringArea, unionPolygons } from "../../../../🔺️polygon/🟦️.ts";
import * as portable from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 🔶️ A simple polygon as its corners in order. */
export type Ring = readonly Point[];

/** 📏️ One straight stretch from `a` to `b`. */
export type Segment = { readonly a: Point; readonly b: Point };

const PARALLEL = 0.05;

/** 📌️ The point of a schema coordinate pair. */
export const point = ([x, y]: Vector2): Point => ({ x, y });

/** ➖️ The difference vector `a − b`. */
export const minus = (a: Point, b: Point): Point => ({ x: a.x - b.x, y: a.y - b.y });

/** ➕️ The point `a + f·b`. */
export const plus = (a: Point, b: Point, f = 1): Point => ({ x: a.x + f * b.x, y: a.y + f * b.y });

/** 📏️ The distance of two points. */
export const distance = (a: Point, b: Point): number => portable.hypot(a.x - b.x, a.y - b.y);

const dot = (a: Point, b: Point): number => a.x * b.x + a.y * b.y;
const cross = (a: Point, b: Point): number => a.x * b.y - a.y * b.x;

/** 🧭️ The unit vector of a segment. */
export const unit = ({ a, b }: Segment): Point => {
  const length = distance(a, b) || 1;
  return { x: (b.x - a.x) / length, y: (b.y - a.y) / length };
};

/** 🔁️ The edges of a ring in order. */
export const edges = (ring: Ring): Segment[] => ring.map((a, i) => ({ a, b: ring[(i + 1) % ring.length]! }));

/** 🧮️ The area of a ring, whatever its orientation. */
export const areaOf = (ring: Ring): number => Math.abs(ringArea(ring));

/** 🧹️ The ring without repeated and collinear corners, so that one wall face is one edge. */
export function simplified(ring: Ring): Point[] {
  const distinct = ring.filter((p, i) => distance(p, ring[(i + 1) % ring.length]!) > 1e-4);
  return distinct.filter((p, i) => {
    const before = distinct[(i + distinct.length - 1) % distinct.length]!;
    const after = distinct[(i + 1) % distinct.length]!;
    return Math.abs(cross(unit({ a: before, b: p }), unit({ a: p, b: after }))) > 1e-4 || dot(minus(p, before), minus(after, p)) < 0;
  });
}

function onSegment(p: Point, { a, b }: Segment): number {
  const d = minus(b, a);
  const t = Math.max(0, Math.min(1, dot(minus(p, a), d) / (dot(d, d) || 1)));
  return distance(p, plus(a, d, t));
}

/** ↔️ The distance of a point to the boundary of a ring. */
export const boundaryDistance = (p: Point, ring: Ring): number => Math.min(...edges(ring).map((edge) => onSegment(p, edge)));

/** 🎯️ Whether a point lies inside a ring (even-odd). */
export function inside(p: Point, ring: Ring): boolean {
  let odd = false;
  for (const { a, b } of edges(ring)) if (a.y > p.y !== b.y > p.y && p.x < a.x + ((p.y - a.y) * (b.x - a.x)) / (b.y - a.y)) odd = !odd;
  return odd;
}

const crosses = (p: Segment, q: Segment): boolean => {
  const side = (s: Segment, x: Point): number => cross(minus(s.b, s.a), minus(x, s.a));
  return side(p, q.a) * side(p, q.b) < -1e-12 && side(q, p.a) * side(q, p.b) < -1e-12;
};

/** ✅️ Whether a ring is a simple polygon with counter-clockwise corners and an area. */
export function isOutline(ring: Ring): boolean {
  if (ring.length < 3 || ringArea(ring) < 1e-4) return false;
  const sides = edges(ring);
  return !sides.some((p, i) => sides.some((q, j) => j > i && crosses(p, q)));
}

type Bounds = { readonly minX: number; readonly maxX: number; readonly minY: number; readonly maxY: number };

/** 📦️ The bounding box of a ring. */
export function bounds(ring: Ring): Bounds {
  const xs = ring.map((p) => p.x);
  const ys = ring.map((p) => p.y);
  return { minX: Math.min(...xs), maxX: Math.max(...xs), minY: Math.min(...ys), maxY: Math.max(...ys) };
}

/** 🔀️ The area two simple polygons share: both areas minus the area of their union. */
export function overlapArea(first: Ring, second: Ring): number {
  const p = bounds(first);
  const q = bounds(second);
  if (p.minX >= q.maxX || q.minX >= p.maxX || p.minY >= q.maxY || q.minY >= p.maxY) return 0;
  const union = unionPolygons([first, second]).reduce((sum, ring) => sum + ringArea(ring), 0);
  return Math.max(0, areaOf(first) + areaOf(second) - union);
}

/** 🪆️ The area of `part` that lies outside `whole`. */
export const outsideArea = (part: Ring, whole: Ring): number => Math.max(0, areaOf(part) - overlapArea(part, whole));

/** ⭕️ The diameter of the largest circle inside a ring (within 5 mm): the clear width of the widest place of a room. */
export function inscribedDiameter(ring: Ring): number {
  const box = bounds(ring);
  const signed = (p: Point): number => (inside(p, ring) ? 1 : -1) * boundaryDistance(p, ring);
  const size = Math.max(Math.min(box.maxX - box.minX, box.maxY - box.minY), 0.05);
  type Cell = { readonly at: Point; readonly half: number; readonly value: number };
  const cell = (x: number, y: number, half: number): Cell => ({ at: { x, y }, half, value: signed({ x, y }) });
  const queue: Cell[] = [];
  for (let x = box.minX; x < box.maxX; x += size) for (let y = box.minY; y < box.maxY; y += size) queue.push(cell(x + size / 2, y + size / 2, size / 2));
  let best = 0;
  while (queue.length > 0) {
    const next = queue.pop()!;
    best = Math.max(best, next.value);
    if (next.value + next.half * Math.SQRT2 - best <= 0.0025) continue;
    const half = next.half / 2;
    for (const dx of [-half, half]) for (const dy of [-half, half]) queue.push(cell(next.at.x + dx, next.at.y + dy, half));
  }
  return best * 2;
}

/** 🚶️ Which of the opening lines of a room a person cannot reach from the first one while keeping `width` clear: the indices of the unreached lines (a grid flood of 5 cm cells). */
export function separated(ring: Ring, lines: readonly Segment[], width: number): number[] {
  if (lines.length < 2) return [];
  const step = 0.05;
  const box = bounds(ring);
  const columns = Math.ceil((box.maxX - box.minX) / step) + 1;
  const rows = Math.ceil((box.maxY - box.minY) / step) + 1;
  const at = (index: number): Point => ({ x: box.minX + (index % columns) * step, y: box.minY + Math.floor(index / columns) * step });
  const free = Array.from({ length: columns * rows }, (_, index) => inside(at(index), ring) && boundaryDistance(at(index), ring) >= width / 2);
  const label = new Int32Array(columns * rows);
  for (let start = 0, next = 1; start < free.length; start++) {
    if (!free[start] || label[start] !== 0) continue;
    const stack = [start];
    label[start] = next;
    while (stack.length > 0) {
      const index = stack.pop()!;
      const column = index % columns;
      for (const other of [column > 0 ? index - 1 : -1, column < columns - 1 ? index + 1 : -1, index - columns, index + columns]) {
        if (other < 0 || other >= free.length || !free[other] || label[other] !== 0) continue;
        label[other] = next;
        stack.push(other);
      }
    }
    next++;
  }
  const near = lines.map((line) => {
    const found = new Set<number>();
    for (let index = 0; index < free.length; index++) if (label[index] !== 0 && onSegment(at(index), line) <= 1) found.add(label[index]!);
    return found;
  });
  let common = [...near[0]!];
  const lost: number[] = [];
  near.forEach((found, index) => {
    const shared = common.filter((value) => found.has(value));
    if (shared.length === 0) lost.push(index);
    else common = shared;
  });
  return lost;
}

/** 🧱️ The wall face of a room an opening line belongs to: the nearest edge parallel to the line, within `reach`, that covers its whole length (to `slack`); undefined if there is none. */
export function wallOf(line: Segment, ring: Ring, reach: number, slack = 0.05): Segment | undefined {
  const along = unit(line);
  let best: Segment | undefined;
  let gap = Infinity;
  for (const edge of edges(simplified(ring))) {
    const direction = unit(edge);
    if (Math.abs(cross(along, direction)) > PARALLEL) continue;
    const length = distance(edge.a, edge.b);
    const offsets = [line.a, line.b].map((p) => Math.abs(cross(direction, minus(p, edge.a))));
    const stations = [line.a, line.b].map((p) => dot(direction, minus(p, edge.a)));
    if (Math.max(...offsets) > reach || Math.min(...stations) < -slack || Math.max(...stations) > length + slack) continue;
    if (Math.max(...offsets) < gap) {
      gap = Math.max(...offsets);
      best = edge;
    }
  }
  return best;
}

/** 🚪️ The quarter disc a door leaf sweeps: hinged at `line.a`, as long as the line, opening to the side `normal` points to; the line is first moved onto the wall face if one is given. */
export function swingSector(line: Segment, normal: Point, wall?: Segment): Point[] {
  const project = (p: Point): Point => (wall === undefined ? p : plus(wall.a, unit(wall), dot(unit(wall), minus(p, wall.a))));
  const hinge = project(line.a);
  const along = unit({ a: hinge, b: project(line.b) });
  const radius = distance(line.a, line.b);
  const side = cross(along, normal) >= 0 ? 1 : -1;
  const across = { x: -along.y * side, y: along.x * side };
  const arc = Array.from({ length: 17 }, (_, i) => {
    const turn = (i * Math.PI) / 32;
    return plus(plus(hinge, along, radius * portable.cos(turn)), across, radius * portable.sin(turn));
  });
  const ring = [hinge, ...arc];
  return ringArea(ring) < 0 ? ring.reverse() : ring;
}

/** ⬅️ The unit normal of a wall face of a counter-clockwise ring, pointing into it. */
export const inward = (wall: Segment): Point => {
  const along = unit(wall);
  return { x: -along.y, y: along.x };
};

/** ▭️ The rectangle in front of a side of a footprint: from the stretch of the side between the stations `from` and `to` (metres from its start) `depth` outwards, shrunk by a centimetre. */
export function zoneBefore(side: Segment, depth: number, from = 0, to = distance(side.a, side.b)): Point[] {
  const along = unit(side);
  const out = { x: along.y, y: -along.x };
  const a = plus(plus(side.a, along, from + 0.01), out, 0.01);
  const b = plus(plus(side.a, along, to - 0.01), out, 0.01);
  return [a, plus(a, out, depth - 0.02), plus(b, out, depth - 0.02), b];
}

/** 🤝️ The length two rooms face each other over walls of at most `reach` thickness. */
export function sharedLength(first: Ring, second: Ring, reach: number): number {
  let total = 0;
  for (const p of edges(simplified(first))) {
    const along = unit(p);
    const length = distance(p.a, p.b);
    for (const q of edges(simplified(second))) {
      if (dot(along, unit(q)) > 0 || Math.abs(cross(along, unit(q))) > PARALLEL || Math.abs(cross(along, minus(q.a, p.a))) > reach) continue;
      const stations = [q.a, q.b].map((x) => dot(along, minus(x, p.a)));
      total += Math.max(0, Math.min(length, Math.max(...stations)) - Math.max(0, Math.min(...stations)));
    }
  }
  return total;
}

/** 🧾️ The smallest rectangle around a footprint that is aligned with one of its edges, corners counter-clockwise. */
export function orientedBox(ring: Ring): Point[] {
  let best: Point[] = [];
  let least = Infinity;
  for (const edge of edges(ring)) {
    const along = unit(edge);
    const across = { x: -along.y, y: along.x };
    const u = ring.map((p) => dot(p, along));
    const v = ring.map((p) => dot(p, across));
    const [u0, u1, v0, v1] = [Math.min(...u), Math.max(...u), Math.min(...v), Math.max(...v)];
    if (distance(edge.a, edge.b) < 1e-6 || (u1 - u0) * (v1 - v0) >= least - 1e-9) continue;
    least = (u1 - u0) * (v1 - v0);
    best = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(([s, t]) => plus(plus({ x: 0, y: 0 }, along, s), across, t));
  }
  return best;
}
