/** ↔️ Analytic path offset: every curve piece is sampled until both it and its offset lie within the tolerance, so the edge count
 * follows the wanted precision and not the distance over the curvature radius. Closed contours are first resolved by the Boolean
 * kernel under the fill rule, so crossing and overlapping contours offset as the area they paint. */
import type { PathGeometrySegment } from "../../../../🟦️.ts";
import { arcGeometry, arcPoint, type Point } from "../../../../🧮️geometry/🟦️.ts";

type Join = "miter" | "round" | "bevel";
type FillRule = "nonzero" | "evenodd";
type Piece = { line: boolean; at: (t: number) => Point; rate: (t: number) => Point };
type Contour = { pieces: Piece[]; closed: boolean; samples: Sample[] };
type Sample = { p: Point; t: Point };
export type OffsetOperand = { contours: Point[][]; fillRule: FillRule };
export type OffsetPlan = { operation: "union" | "difference"; operands: [OffsetOperand, OffsetOperand] };

const MITER_LIMIT = 4, MAX_DEPTH = 12, MAX_ARC_STEPS = 4096, SAME = 1e-9, STRAIGHT = 1e-6, ALIGNED = 0.7;

const lerp = (a: Point, b: Point, t: number): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
const unit = (x: number, y: number): Point | null => { const length = Math.hypot(x, y); return length > SAME ? [x / length, y / length] : null; };
const left = (t: Point): Point => [-t[1], t[0]];
const reach = (p: Point, t: Point, h: number): Point => [p[0] - t[1] * h, p[1] + t[0] * h];

function toSegment(point: Point, a: Point, b: Point): number {
  const x = b[0] - a[0], y = b[1] - a[1], square = x * x + y * y;
  const along = square > 0 ? Math.min(1, Math.max(0, ((point[0] - a[0]) * x + (point[1] - a[1]) * y) / square)) : 0;
  return Math.hypot(point[0] - a[0] - x * along, point[1] - a[1] - y * along);
}

const cubic = (p0: Point, c1: Point, c2: Point, p1: Point): Piece => ({
  line: false,
  at: t => { const u = 1 - t; return [0, 1].map(axis => u * u * u * p0[axis]! + 3 * u * u * t * c1[axis]! + 3 * u * t * t * c2[axis]! + t * t * t * p1[axis]!) as Point; },
  rate: t => { const u = 1 - t; return [0, 1].map(axis => 3 * (u * u * (c1[axis]! - p0[axis]!) + 2 * u * t * (c2[axis]! - c1[axis]!) + t * t * (p1[axis]! - c2[axis]!))) as Point; },
});
const straight = (a: Point, b: Point): Piece => ({ line: true, at: t => lerp(a, b, t), rate: () => [b[0] - a[0], b[1] - a[1]] });

function contoursOf(segments: readonly PathGeometrySegment[], closed: boolean): Contour[] {
  const contours: Contour[] = [];
  let pieces: Piece[] = [], pen: Point = [0, 0], start: Point = [0, 0];
  const flush = () => {
    if (!pieces.length) return;
    if (closed && Math.hypot(pen[0] - start[0], pen[1] - start[1]) > SAME) pieces.push(straight(pen, start));
    contours.push({ pieces, closed, samples: [] });
    pieces = [];
  };
  for (const segment of segments) {
    if (segment.kind === "move") { flush(); pen = start = segment.to; continue; }
    if (segment.kind === "close") { if (Math.hypot(pen[0] - start[0], pen[1] - start[1]) > SAME) pieces.push(straight(pen, start)); pen = start; continue; }
    const from = pen;
    if (segment.kind === "line") pieces.push(straight(from, segment.to));
    else if (segment.kind === "cubic") pieces.push(cubic(from, segment.ctrl1, segment.ctrl2, segment.to));
    else if (segment.kind === "quad") pieces.push(cubic(from, lerp(from, segment.ctrl, 2 / 3), lerp(segment.to, segment.ctrl, 2 / 3), segment.to));
    else {
      const arc = arcGeometry(from, [segment.rx, segment.ry], segment.rotation, segment.largeArc, segment.sweep, segment.to);
      pieces.push(arc ? { line: false, at: t => arcPoint(arc, t), rate: t => { const a = arcPoint(arc, t - 1e-6), b = arcPoint(arc, t + 1e-6); return [(b[0] - a[0]) / 2e-6, (b[1] - a[1]) / 2e-6]; } } : straight(from, segment.to));
    }
    pen = segment.to;
  }
  flush();
  return contours;
}

const between = (a: Point, b: Point): Point | null => unit(b[0] - a[0], b[1] - a[1]);

function tangent(piece: Piece, t: number): Point {
  const rate = piece.rate(t);
  return unit(rate[0], rate[1]) ?? (t < 0.5 ? between(piece.at(t), piece.at(t + 1e-4)) : between(piece.at(t - 1e-4), piece.at(t))) ?? between(piece.at(0), piece.at(1)) ?? [1, 0];
}

function sample(piece: Piece, distance: number, tolerance: number, out: Sample[]): void {
  const at = (t: number): Sample => ({ p: piece.at(t), t: tangent(piece, t) });
  if (piece.line) {
    const a = piece.at(0), b = piece.at(1), t = unit(b[0] - a[0], b[1] - a[1]);
    if (t) out.push({ p: a, t }, { p: b, t });
    return;
  }
  const split = (from: number, to: number, a: Sample, b: Sample, depth: number): void => {
    const flat = depth >= MAX_DEPTH || [0.25, 0.5, 0.75].every(share => {
      const inner = at(from + (to - from) * share);
      return toSegment(inner.p, a.p, b.p) <= tolerance && [distance, -distance].every(h => toSegment(reach(inner.p, inner.t, h), reach(a.p, a.t, h), reach(b.p, b.t, h)) <= tolerance);
    });
    if (flat) { out.push(b); return; }
    const middle = (from + to) / 2, m = at(middle);
    split(from, middle, a, m, depth + 1);
    split(middle, to, m, b, depth + 1);
  };
  out.push(at(0));
  for (let part = 0; part < 4; part++) split(part / 4, (part + 1) / 4, at(part / 4), at((part + 1) / 4), 0);
}

function winding(contours: readonly Contour[], point: Point): number {
  let total = 0;
  for (const { samples } of contours) for (let index = 0; index < samples.length; index++) {
    const a = samples[index]!.p, b = samples[(index + 1) % samples.length]!.p;
    const side = (b[0] - a[0]) * (point[1] - a[1]) - (point[0] - a[0]) * (b[1] - a[1]);
    if (a[1] <= point[1] && b[1] > point[1] && side > 0) total++;
    else if (a[1] > point[1] && b[1] <= point[1] && side < 0) total--;
  }
  return total;
}

/** 🧭️ The contour walked with the filled side on its left, or nothing when fill lies on both sides of it. */
function oriented(contours: readonly Contour[], contour: Contour, rule: FillRule): Sample[] | null {
  const samples = contour.samples, filled = (point: Point) => { const turns = winding(contours, point); return rule === "evenodd" ? Math.abs(turns) % 2 === 1 : turns !== 0; };
  const edges = samples.map((entry, index) => [entry.p, samples[(index + 1) % samples.length]!.p] as const).filter(([a, b]) => between(a, b));
  for (let attempt = 0; attempt < Math.min(32, edges.length); attempt++) {
    const [a, b] = edges[Math.floor(attempt * edges.length / Math.min(32, edges.length))]!, along = between(a, b)!;
    const middle = lerp(a, b, 0.5), normal = left(along), step = 1e-6;
    const onLeft = filled([middle[0] + normal[0] * step, middle[1] + normal[1] * step]), onRight = filled([middle[0] - normal[0] * step, middle[1] - normal[1] * step]);
    if (onLeft !== onRight) return onLeft ? samples : reversed(samples);
  }
  return null;
}

const outlines = (contours: readonly Contour[]): Point[][] => contours
  .map(({ samples }) => samples.map(entry => entry.p).filter((p, index, all) => !index || Math.hypot(p[0] - all[index - 1]![0], p[1] - all[index - 1]![1]) > SAME))
  .filter(points => points.length > 2);
const cell = (p: Point): string => `${Math.round(p[0] * 1e6)} ${Math.round(p[1] * 1e6)}`;

/** 🧶️ Gives every vertex of a resolved ring the true curve tangents of the sample it came from; crossings keep their chords. */
function tangents(rings: readonly Point[][], contours: readonly Contour[]): Contour[] {
  const known = new Map<string, Point[]>();
  for (const { samples } of contours) for (const { p, t } of samples) (known.get(cell(p)) ?? known.set(cell(p), []).get(cell(p))!).push(t);
  const along = (p: Point, chord: Point): Point => {
    let best: Point = chord, score = ALIGNED;
    for (const t of known.get(cell(p)) ?? []) {
      const dot = t[0] * chord[0] + t[1] * chord[1];
      if (Math.abs(dot) > score) { score = Math.abs(dot); best = dot < 0 ? [-t[0], -t[1]] : t; }
    }
    return best;
  };
  return rings.map(ring => {
    const points = ring.filter((p, index) => { const next = ring[(index + 1) % ring.length]!; return Math.hypot(p[0] - next[0], p[1] - next[1]) > SAME; });
    return { pieces: [], closed: true, samples: points.flatMap((p, index) => {
      const into = between(points[(index + points.length - 1) % points.length]!, p)!, out = between(p, points[(index + 1) % points.length]!)!;
      return [{ p, t: along(p, into) }, { p, t: along(p, out) }];
    }) };
  }).filter(contour => contour.samples.length > 4);
}

const reversed = (samples: readonly Sample[]): Sample[] => [...samples].reverse().map(({ p, t }) => ({ p, t: [-t[0], -t[1]] }));

/** 🧵️ The raw offset of one walk `distance` to its right: true normals along curves, a join across every gap and a fold
 * through the corner point wherever the two sides overlap. */
function ring(samples: readonly Sample[], distance: number, join: Join, tolerance: number): Point[] {
  const corners: { p: Point; into: Point; out: Point }[] = [];
  for (const { p, t } of samples) {
    const last = corners.at(-1);
    if (last && Math.hypot(p[0] - last.p[0], p[1] - last.p[1]) <= SAME) last.out = t;
    else corners.push({ p, into: t, out: t });
  }
  const first = corners[0], last = corners.at(-1);
  if (first && last && corners.length > 1 && Math.hypot(first.p[0] - last.p[0], first.p[1] - last.p[1]) <= SAME) { first.into = last.into; corners.pop(); }
  const points: Point[] = [], h = -distance;
  for (const { p, into, out } of corners) {
    const a = reach(p, into, h), b = reach(p, out, h), cross = into[0] * out[1] - into[1] * out[0], dot = into[0] * out[0] + into[1] * out[1];
    const reversal = dot < -1 + STRAIGHT;
    if (Math.abs(cross) < STRAIGHT && dot > 0) points.push(a);
    else if (!reversal && cross * distance < 0) points.push(a, p, b);
    else if (join === "round") {
      const sweep = reversal ? Math.PI * Math.sign(distance) : Math.atan2(cross, dot), start = Math.atan2(a[1] - p[1], a[0] - p[0]), radius = Math.abs(distance);
      const steps = Math.min(MAX_ARC_STEPS, Math.max(1, Math.ceil(Math.abs(sweep) / (2 * Math.acos(Math.max(-1, 1 - tolerance / radius))))));
      for (let step = 0; step <= steps; step++) points.push([p[0] + radius * Math.cos(start + sweep * step / steps), p[1] + radius * Math.sin(start + sweep * step / steps)]);
    } else if (join === "miter" && !reversal && Math.sqrt(2 / (1 + dot)) <= MITER_LIMIT) points.push(a, [p[0] - (into[1] + out[1]) * h / (1 + dot), p[1] + (into[0] + out[0]) * h / (1 + dot)], b);
    else points.push(a, b);
  }
  return points;
}

/** ⏱️ One curve piece or one contour per call. A closed path asks once for `resolution`, the Boolean that cleans its area, and
 * takes it back through `accept`; `plan` is the Boolean that unites the raw rings once `advance` returns true. */
export class OffsetBuilder {
  private readonly contours: Contour[];
  private readonly rings: Point[][] = [];
  private contour = 0;
  private piece = 0;
  private walked = 0;
  private boundary: Contour[] | null = null;
  private readonly distance: number;
  private readonly join: Join;
  private readonly fillRule: FillRule;
  private readonly closed: boolean;
  private readonly tolerance: number;

  constructor(segments: readonly PathGeometrySegment[], fillRule: FillRule, closed: boolean, distance: number, join: Join, tolerance: number) {
    this.contours = contoursOf(segments, closed);
    this.distance = distance;
    this.join = join;
    this.fillRule = fillRule;
    this.closed = closed;
    this.tolerance = tolerance;
  }

  advance(): boolean {
    const contour = this.contours[this.contour];
    if (contour) {
      sample(contour.pieces[this.piece++]!, Math.abs(this.distance), this.tolerance, contour.samples);
      if (this.piece >= contour.pieces.length) { this.contour++; this.piece = 0; }
      return false;
    }
    if (this.closed && !this.boundary) return false;
    const walked = this.boundary ?? this.contours, next = walked[this.walked];
    if (!next) return true;
    this.walked++;
    if (!next.samples.length) return false;
    const walk = this.closed ? oriented(walked, next, "evenodd") : [...next.samples, ...reversed(next.samples)];
    if (walk) this.rings.push(ring(walk, this.closed ? this.distance : Math.abs(this.distance), this.join, this.tolerance));
    return false;
  }

  resolution(): OffsetPlan | null {
    if (!this.closed || this.boundary || this.contour < this.contours.length) return null;
    return { operation: "union", operands: [{ contours: outlines(this.contours), fillRule: this.fillRule }, { contours: [], fillRule: "nonzero" }] };
  }

  accept(rings: Point[][]): void {
    this.boundary = tangents(rings, this.contours);
  }

  plan(): OffsetPlan {
    if (!this.closed) return { operation: "union", operands: [{ contours: this.rings, fillRule: "nonzero" }, { contours: [], fillRule: "nonzero" }] };
    const fill: OffsetOperand = { contours: outlines(this.boundary!), fillRule: "evenodd" };
    if (this.distance > 0) return { operation: "union", operands: [fill, { contours: this.rings, fillRule: "nonzero" }] };
    const all = [...fill.contours.flat(), ...this.rings.flat()], margin = 2 * Math.abs(this.distance) + 1;
    let low: Point = [Infinity, Infinity], high: Point = [-Infinity, -Infinity];
    for (const [x, y] of all) { low = [Math.min(low[0], x), Math.min(low[1], y)]; high = [Math.max(high[0], x), Math.max(high[1], y)]; }
    const box: Point[] = [[low[0] - margin, low[1] - margin], [high[0] + margin, low[1] - margin], [high[0] + margin, high[1] + margin], [low[0] - margin, high[1] + margin]];
    return { operation: "difference", operands: [fill, { contours: [box, ...this.rings.map(points => [...points].reverse())], fillRule: "nonzero" }] };
  }

  /** 🚧️ An outward offset of a path with any extent covers something: an empty result is a fault, never an answer. */
  keepsArea(): boolean {
    return (!this.closed || this.distance > 0) && this.contours.some(contour => contour.samples.length > 0);
  }

  /** 🧹️ Drops result rings left by a contour that inverted: a true offset boundary keeps the distance from the input. */
  trim(rings: Point[][]): Point[][] {
    if (!this.closed) return rings;
    const least = Math.abs(this.distance) - 4 * this.tolerance;
    const distanceTo = (point: Point) => this.boundary!.reduce((best, { samples }) => samples.reduce((near, entry, index) => Math.min(near, toSegment(point, entry.p, samples[(index + 1) % samples.length]!.p)), best), Infinity);
    return rings.filter(points => Array.from({ length: Math.min(8, points.length) }, (_, k) => points[Math.floor(k * points.length / Math.min(8, points.length))]!).some(point => distanceTo(point) >= least));
  }
}
