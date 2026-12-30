/** 📐️ Planar geometry of the depiction: polyline simplification, exact hidden-line clipping against filled occluders, arrow, arc and tapered-strip outlines.
 *
 * Everything works in one plane with y down (paper millimetres) but is unit-free; tolerances are passed in.
 *
 * @see ../../🔗️contracts/🟦️.ts — {@link PathCommand}
 */
import type { PathCommand } from "../../🔗️contracts/🟦️.ts";
import * as portable from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 📍️ A planar point. */
export type Vec = { readonly x: number; readonly y: number };

/** ⭕️ A polygon or polyline ring. */
export type Ring = readonly Vec[];

/** 📦️ An axis-aligned box. */
export type Box = { readonly minX: number; readonly minY: number; readonly maxX: number; readonly maxY: number };

/** 🧱️ A filled shape that hides everything of lower z behind it (even-odd across its rings). */
export type Occluder = { readonly rings: readonly Ring[]; readonly box: Box };

/** 🖍️ A visible stretch of an outline after hidden-line removal. */
export type Run = { readonly points: readonly Vec[]; readonly closed: boolean };

/** ➕️ The sum of two vectors. */
export const add = (a: Vec, b: Vec): Vec => ({ x: a.x + b.x, y: a.y + b.y });

/** ➖️ The difference `a − b`. */
export const sub = (a: Vec, b: Vec): Vec => ({ x: a.x - b.x, y: a.y - b.y });

/** ✖️ A vector scaled by a factor. */
export const scale = (a: Vec, factor: number): Vec => ({ x: a.x * factor, y: a.y * factor });

/** 📏️ The Euclidean length. */
export const length = (a: Vec): number => portable.hypot(a.x, a.y);

/** 🧭️ The unit vector, or the zero vector for a zero input. */
export function unit(a: Vec): Vec {
  const l = length(a);
  return l < 1e-12 ? { x: 0, y: 0 } : { x: a.x / l, y: a.y / l };
}

/** ↺️ The vector rotated a quarter turn clockwise on screen (y down): `(x, y) → (−y, x)`. */
export const perp = (a: Vec): Vec => ({ x: -a.y, y: a.x });

/** 🔀️ The point at fraction `t` between two points. */
export const lerp = (a: Vec, b: Vec, t: number): Vec => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });

/** 📦️ The box of all rings, `null` when there are no points. */
export function boxOf(rings: readonly Ring[]): Box | null {
  let box: Box | null = null;
  for (const ring of rings)
    for (const p of ring) box = box === null ? { minX: p.x, minY: p.y, maxX: p.x, maxY: p.y } : { minX: Math.min(box.minX, p.x), minY: Math.min(box.minY, p.y), maxX: Math.max(box.maxX, p.x), maxY: Math.max(box.maxY, p.y) };
  return box;
}

function distanceToSegment(p: Vec, a: Vec, b: Vec): number {
  const d = sub(b, a);
  const l2 = d.x * d.x + d.y * d.y;
  const t = l2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * d.x + (p.y - a.y) * d.y) / l2));
  return portable.hypot(p.x - (a.x + d.x * t), p.y - (a.y + d.y * t));
}

function simplifyOpen(points: readonly Vec[], tolerance: number): Vec[] {
  if (points.length < 3) return [...points];
  const keep = new Uint8Array(points.length);
  keep[0] = keep[points.length - 1] = 1;
  const stack: [number, number][] = [[0, points.length - 1]];
  while (stack.length) {
    const [from, to] = stack.pop()!;
    let worst = -1;
    let at = -1;
    for (let i = from + 1; i < to; i++) {
      const d = distanceToSegment(points[i]!, points[from]!, points[to]!);
      if (d > worst) {
        worst = d;
        at = i;
      }
    }
    if (worst > tolerance) {
      keep[at] = 1;
      stack.push([from, at], [at, to]);
    }
  }
  return points.filter((_, i) => keep[i] === 1);
}

/** ✂️ Douglas–Peucker simplification; closed rings are split at their farthest vertex pair so extreme points survive. */
export function simplify(points: Ring, closed: boolean, tolerance: number): Vec[] {
  if (!closed || points.length < 5) return simplifyOpen(points, tolerance);
  let far = 0;
  let best = -1;
  for (let i = 1; i < points.length; i++) {
    const d = length(sub(points[i]!, points[0]!));
    if (d > best) {
      best = d;
      far = i;
    }
  }
  const first = simplifyOpen(points.slice(0, far + 1), tolerance);
  const second = simplifyOpen([...points.slice(far), points[0]!], tolerance);
  return [...first, ...second.slice(1, -1)];
}

/** 🗂️ The edges of rings (from `from[k]` to `to[k]`, each vertex once as a `to`) listed in equal horizontal bands, so a query near one height visits the edges that reach it only. */
type Banded = { readonly from: Vec[]; readonly to: Vec[]; readonly first: number; readonly per: number; readonly bands: number[][]; readonly stamp: Int32Array };

const BANDED = new WeakMap<readonly Ring[], Banded>();
const EDGES_PER_BAND = 4;
const MOST_BANDS = 256;
let visit = 0;

function banded(rings: readonly Ring[]): Banded {
  let made = BANDED.get(rings);
  if (made !== undefined) return made;
  const from: Vec[] = [];
  const to: Vec[] = [];
  let low = Infinity;
  let high = -Infinity;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      from.push(ring[j]!);
      to.push(ring[i]!);
      if (ring[i]!.y < low) low = ring[i]!.y;
      if (ring[i]!.y > high) high = ring[i]!.y;
    }
  const count = high > low ? Math.max(1, Math.min(MOST_BANDS, Math.floor(from.length / EDGES_PER_BAND))) : 1;
  made = { from, to, first: low, per: high > low ? (high - low) / count : 1, bands: Array.from({ length: count }, () => []), stamp: new Int32Array(from.length) };
  for (let k = 0; k < from.length; k++) {
    const [y0, y1] = from[k]!.y < to[k]!.y ? [from[k]!.y, to[k]!.y] : [to[k]!.y, from[k]!.y];
    for (let band = bandOf(made, y0), last = bandOf(made, y1); band <= last; band++) made.bands[band]!.push(k);
  }
  BANDED.set(rings, made);
  return made;
}

const bandOf = (edges: Banded, y: number): number => {
  const at = Math.floor((y - edges.first) / edges.per);
  return at > 0 ? (at < edges.bands.length ? at : edges.bands.length - 1) : 0;
};

/** 🚶️ Calls `each` once for every edge that reaches a height between `low` and `high`, and for a few beside them. */
function near(edges: Banded, low: number, high: number, each: (a: Vec, b: Vec) => void): void {
  const first = bandOf(edges, low);
  const last = bandOf(edges, high);
  if (first === last) {
    for (const k of edges.bands[first]!) each(edges.from[k]!, edges.to[k]!);
    return;
  }
  visit = visit === 0x7fffffff ? 1 : visit + 1;
  for (let band = first; band <= last; band++)
    for (const k of edges.bands[band]!) {
      if (edges.stamp[k] === visit) continue;
      edges.stamp[k] = visit;
      each(edges.from[k]!, edges.to[k]!);
    }
}

/** 📏️ {@link distanceToSegment} `<= limit`, the rounded length only computed when the squares cannot decide. */
function reaches(p: Vec, a: Vec, b: Vec, limit: number): boolean {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const l2 = dx * dx + dy * dy;
  const t = l2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2));
  const ex = p.x - (a.x + dx * t);
  const ey = p.y - (a.y + dy * t);
  return ex * ex + ey * ey <= limit * limit * (1 + 1e-9) && portable.hypot(ex, ey) <= limit;
}

function pointInRings(p: Vec, rings: readonly Ring[], eps: number): boolean {
  let inside = false;
  let edge = false;
  near(banded(rings), p.y - eps, p.y + eps, (b, a) => {
    if (p.x >= (a.x < b.x ? a.x : b.x) - eps && p.x <= (a.x < b.x ? b.x : a.x) + eps && p.y >= (a.y < b.y ? a.y : b.y) - eps && p.y <= (a.y < b.y ? b.y : a.y) + eps && reaches(p, a, b, eps)) edge = true;
    if (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x) inside = !inside;
  });
  return !edge && inside;
}

/** 🎯️ Whether a point lies inside the rings (even-odd; on an edge counts as outside). */
export const pointInside = (p: Vec, rings: readonly Ring[]): boolean => pointInRings(p, rings, 0);

function crossings(a: Vec, b: Vec, occluder: Occluder): number[] {
  const minX = Math.min(a.x, b.x);
  const maxX = Math.max(a.x, b.x);
  const minY = Math.min(a.y, b.y);
  const maxY = Math.max(a.y, b.y);
  if (maxX < occluder.box.minX || minX > occluder.box.maxX || maxY < occluder.box.minY || minY > occluder.box.maxY) return [];
  const out: number[] = [];
  const d1 = sub(b, a);
  near(banded(occluder.rings), minY, maxY, (c, r) => {
    if ((c.x < minX && r.x < minX) || (c.x > maxX && r.x > maxX) || (c.y < minY && r.y < minY) || (c.y > maxY && r.y > maxY)) return;
    const d2 = sub(r, c);
    const denom = d1.x * d2.y - d1.y * d2.x;
    if (Math.abs(denom) < 1e-12) return;
    const ca = sub(c, a);
    const t = (ca.x * d2.y - ca.y * d2.x) / denom;
    const u = (ca.x * d1.y - ca.y * d1.x) / denom;
    if (t > 1e-9 && t < 1 - 1e-9 && u >= 0 && u <= 1) out.push(t);
  });
  return out;
}

/** 🤝️ The stretches of the outline runs of a shape that still bound its surface once it is joined with the `mates` of the same surface: a stretch with the surface on both sides (inside the shape or a mate) is dropped. `probe` is the distance of the two side probes. */
export function boundaryRuns(runs: readonly Run[], own: Occluder, mates: readonly Occluder[], probe: number): Run[] {
  if (mates.length === 0) return [...runs];
  const surfaces = [own, ...mates];
  const covered = (p: Vec): boolean => surfaces.some((o) => p.x >= o.box.minX - probe && p.x <= o.box.maxX + probe && p.y >= o.box.minY - probe && p.y <= o.box.maxY + probe && pointInRings(p, o.rings, 0));
  const out: Run[] = [];
  for (const run of runs) {
    const n = run.points.length;
    const edges = run.closed ? n : n - 1;
    const parts: Vec[][] = [];
    let current: Vec[] = [];
    let dropped = false;
    for (let i = 0; i < edges; i++) {
      const a = run.points[i]!;
      const b = run.points[(i + 1) % n]!;
      const d = sub(b, a);
      const l = portable.hypot(d.x, d.y);
      if (l === 0) continue;
      const u = { x: d.x / l, y: d.y / l };
      const [left, right] = a.x < b.x ? [a.x - probe, b.x + probe] : [b.x - probe, a.x + probe];
      const [bottom, top] = a.y < b.y ? [a.y - probe, b.y + probe] : [b.y - probe, a.y + probe];
      const cuts: number[] = [];
      for (const o of surfaces) {
        if (o.box.minX > right || o.box.maxX < left || o.box.minY > top || o.box.maxY < bottom) continue;
        for (const t of crossings(a, b, o)) if (t > 0 && t < 1) cuts.push(t);
        near(banded(o.rings), bottom, top, (_, v) => {
          if (v.x < left || v.x > right || v.y < bottom || v.y > top || !reaches(v, a, b, probe)) return;
          const t = ((v.x - a.x) * u.x + (v.y - a.y) * u.y) / l;
          if (t > 0 && t < 1) cuts.push(t);
        });
      }
      const ts = [0, ...cuts.sort((x, y) => x - y), 1];
      for (let k = 0; k + 1 < ts.length; k++) {
        const t0 = ts[k]!;
        const t1 = ts[k + 1]!;
        if ((t1 - t0) * l < probe) continue;
        const mid = lerp(a, b, (t0 + t1) / 2);
        const inner = covered({ x: mid.x - u.y * probe, y: mid.y + u.x * probe }) && covered({ x: mid.x + u.y * probe, y: mid.y - u.x * probe });
        if (inner) {
          dropped = true;
          if (current.length > 1) parts.push(current);
          current = [];
        } else {
          const from = lerp(a, b, t0);
          const last = current[current.length - 1];
          if (last === undefined || portable.hypot(last.x - from.x, last.y - from.y) > probe) {
            if (current.length > 1) parts.push(current);
            current = [from];
          }
          current.push(lerp(a, b, t1));
        }
      }
    }
    if (current.length > 1) parts.push(current);
    if (!dropped) out.push(run);
    else out.push(...parts.map((points) => ({ points, closed: false })));
  }
  return out;
}

function overlaps(box: Box, other: Box, pad: number): boolean {
  return box.minX <= other.maxX + pad && box.maxX >= other.minX - pad && box.minY <= other.maxY + pad && box.maxY >= other.minY - pad;
}

/** 🕳️ The visible stretches of one outline after removing every part inside an occluder; an untouched closed ring comes back closed. */
export function visibleRuns(points: Ring, closed: boolean, occluders: readonly Occluder[], eps: number): Run[] {
  const box = boxOf([points]);
  if (box === null || points.length < 2) return [];
  const relevant = occluders.filter((o) => overlaps(box, o.box, eps));
  if (relevant.length === 0) return [{ points, closed }];
  const n = points.length;
  const edges = closed ? n : n - 1;
  const runs: Vec[][] = [];
  let current: Vec[] = [];
  let firstVisible = false;
  let lastVisible = false;
  for (let i = 0; i < edges; i++) {
    const a = points[i]!;
    const b = points[(i + 1) % n]!;
    const ts = [0, ...relevant.flatMap((o) => crossings(a, b, o)).sort((x, y) => x - y), 1];
    for (let k = 0; k + 1 < ts.length; k++) {
      const t0 = ts[k]!;
      const t1 = ts[k + 1]!;
      if (t1 - t0 < 1e-9) continue;
      const mid = lerp(a, b, (t0 + t1) / 2);
      const hidden = relevant.some((o) => mid.x >= o.box.minX - eps && mid.x <= o.box.maxX + eps && mid.y >= o.box.minY - eps && mid.y <= o.box.maxY + eps && pointInRings(mid, o.rings, eps));
      if (i === 0 && k === 0) firstVisible = !hidden;
      lastVisible = !hidden;
      if (hidden) {
        if (current.length > 1) runs.push(current);
        current = [];
      } else {
        if (current.length === 0) current.push(lerp(a, b, t0));
        current.push(lerp(a, b, t1));
      }
    }
  }
  if (current.length > 1) runs.push(current);
  if (closed && runs.length === 1 && firstVisible && lastVisible && runs[0]!.length >= n) return [{ points: runs[0]!.slice(0, -1), closed: true }];
  if (closed && runs.length > 1 && firstVisible && lastVisible) {
    const last = runs.pop()!;
    runs[0] = [...last, ...runs[0]!.slice(1)];
  }
  return runs.map((r) => ({ points: r, closed: false }));
}

/** ✂️ The stretches of the segment `a → b` that lie inside the rings (even-odd across all rings), in order along the segment. */
export function clipSegmentToRings(a: Vec, b: Vec, rings: readonly Ring[]): [Vec, Vec][] {
  const d1 = sub(b, a);
  const ts: number[] = [0, 1];
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const c = ring[j]!;
      const d2 = sub(ring[i]!, c);
      const denom = d1.x * d2.y - d1.y * d2.x;
      if (Math.abs(denom) < 1e-12) continue;
      const ca = sub(c, a);
      const t = (ca.x * d2.y - ca.y * d2.x) / denom;
      const u = (ca.x * d1.y - ca.y * d1.x) / denom;
      if (t > 0 && t < 1 && u >= 0 && u < 1) ts.push(t);
    }
  ts.sort((p, q) => p - q);
  const out: [Vec, Vec][] = [];
  for (let k = 0; k + 1 < ts.length; k++) {
    const t0 = ts[k]!;
    const t1 = ts[k + 1]!;
    if (t1 - t0 < 1e-9) continue;
    const mid = lerp(a, b, (t0 + t1) / 2);
    if (pointInRings(mid, rings, 0)) out.push([lerp(a, b, t0), lerp(a, b, t1)]);
  }
  return out;
}

/** ✒️ Move/line commands through the points of a ring, closed with `Z` when requested. */
export function commandsOf(points: Ring, closed: boolean): PathCommand[] {
  const out: PathCommand[] = points.map((p, i) => ({ op: i === 0 ? "M" : "L", x: p.x, y: p.y }));
  if (closed && points.length > 2) out.push({ op: "Z" });
  return out;
}

/** ✒️ Commands of several rings as subpaths of one path. */
export const ringsCommands = (rings: readonly Ring[], closed: boolean): PathCommand[] => rings.flatMap((r) => commandsOf(r, closed));

/** ⭕️ A circle as four cubic Béziers. */
export function circleCommands(c: Vec, r: number): PathCommand[] {
  const k = 0.5522847498 * r;
  return [
    { op: "M", x: c.x + r, y: c.y },
    { op: "C", x1: c.x + r, y1: c.y + k, x2: c.x + k, y2: c.y + r, x: c.x, y: c.y + r },
    { op: "C", x1: c.x - k, y1: c.y + r, x2: c.x - r, y2: c.y + k, x: c.x - r, y: c.y },
    { op: "C", x1: c.x - r, y1: c.y - k, x2: c.x - k, y2: c.y - r, x: c.x, y: c.y - r },
    { op: "C", x1: c.x + k, y1: c.y - r, x2: c.x + r, y2: c.y - k, x: c.x + r, y: c.y },
    { op: "Z" },
  ];
}

/** 🥧️ A closed pie sector of a circle between two screen angles (radians, y down). */
export function sectorCommands(c: Vec, r: number, from: number, to: number): PathCommand[] {
  return [{ op: "M", x: c.x, y: c.y }, { op: "L", x: c.x + r * portable.cos(from), y: c.y + r * portable.sin(from) }, ...arcSegments(c, r, from, to - from), { op: "Z" }];
}

/** 🌀️ Cubic Bézier segments of an arc around a centre from a screen angle through a signed sweep (radians, y down). */
export function arcSegments(c: Vec, r: number, from: number, sweep: number): PathCommand[] {
  const count = Math.max(1, Math.ceil(Math.abs(sweep) / (Math.PI / 2) - 1e-9));
  const step = sweep / count;
  const h = (4 / 3) * portable.tan(step / 4) * r;
  const out: PathCommand[] = [];
  for (let i = 0; i < count; i++) {
    const a0 = from + i * step;
    const a1 = a0 + step;
    out.push({ op: "C", x1: c.x + r * portable.cos(a0) - h * portable.sin(a0), y1: c.y + r * portable.sin(a0) + h * portable.cos(a0), x2: c.x + r * portable.cos(a1) + h * portable.sin(a1), y2: c.y + r * portable.sin(a1) - h * portable.cos(a1), x: c.x + r * portable.cos(a1), y: c.y + r * portable.sin(a1) });
  }
  return out;
}

/** 🌀️ An open arc path starting at its first point. */
export function arcCommands(c: Vec, r: number, from: number, sweep: number): PathCommand[] {
  return [{ op: "M", x: c.x + r * portable.cos(from), y: c.y + r * portable.sin(from) }, ...arcSegments(c, r, from, sweep)];
}

/** ➡️ The filled outline of an arrow of length `reach` whose tip is `head` and that points along the unit vector `direction`: a thin shaft and a triangular head. Every point is the head plus an offset that `direction`, `reach` and the widths alone decide, so an arrow moved across the sheet keeps its shape to the last bit (a direction taken back from two sheet points would round with their position). */
export function arrowOutline(head: Vec, direction: Vec, reach: number, shaft: number, headLength: number, headWidth: number): Vec[] {
  const n = perp(direction);
  const hl = Math.min(headLength, reach * 0.6);
  const hw = headWidth * (hl / headLength);
  const at = (back: number, side: number): Vec => ({ x: head.x - direction.x * back + n.x * side, y: head.y - direction.y * back + n.y * side });
  return [at(reach, shaft / 2), at(hl, shaft / 2), at(hl, hw / 2), head, at(hl, -hw / 2), at(hl, -shaft / 2), at(reach, -shaft / 2)];
}

/** 🔺️ A triangular arrow head with its tip at `tip` pointing along `direction`. */
export function headOutline(tip: Vec, direction: Vec, headLength: number, headWidth: number): Vec[] {
  const u = unit(direction);
  const base = sub(tip, scale(u, headLength));
  const n = perp(u);
  return [tip, add(base, scale(n, headWidth / 2)), sub(base, scale(n, headWidth / 2))];
}

/** 〰️ The two offset boundaries of a polyline with per-point widths, for tapered strips; returns `[left, right]`. */
export function strip(points: Ring, widths: readonly number[]): [Vec[], Vec[]] {
  const left: Vec[] = [];
  const right: Vec[] = [];
  for (let i = 0; i < points.length; i++) {
    const a = points[Math.max(0, i - 1)]!;
    const b = points[Math.min(points.length - 1, i + 1)]!;
    const n = perp(unit(sub(b, a)));
    const w = (widths[i] ?? 0) / 2;
    left.push(add(points[i]!, scale(n, w)));
    right.push(sub(points[i]!, scale(n, w)));
  }
  return [left, right];
}
