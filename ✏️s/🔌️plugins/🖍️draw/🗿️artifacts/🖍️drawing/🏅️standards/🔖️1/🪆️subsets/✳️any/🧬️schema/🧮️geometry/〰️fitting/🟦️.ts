/** 〰️ Freehand stroke fitting, the twin of the Rust module (P. J. Schneider, Graphics Gems, 1990). */
import type { PathSegment } from "@semio-tech/framework/2d";

type Point = [number, number];
type Curve = [Point, Point, Point, Point];

export const STROKE_WINDOW = 128;
export const STROKE_CUT = 96;
export const STROKE_CURVE_CAPACITY = 1024;
export const STROKE_CORNER_ANGLE = Math.PI / 3;

const add = (a: Point, b: Point): Point => [a[0] + b[0], a[1] + b[1]];
const sub = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1]];
const scale = (a: Point, s: number): Point => [a[0] * s, a[1] * s];
const dot = (a: Point, b: Point) => a[0] * b[0] + a[1] * b[1];
const length = (a: Point) => Math.hypot(a[0], a[1]);
const unit = (a: Point): Point => { const l = length(a); return l > 0 ? scale(a, 1 / l) : [0, 0]; };

function ahead(points: Point[], index: number, reach: number): number {
  for (let other = index + 1; other < points.length; other++) if (length(sub(points[other]!, points[index]!)) >= reach) return other;
  return points.length - 1;
}

function behind(points: Point[], index: number, reach: number): number {
  for (let other = index - 1; other >= 0; other--) if (length(sub(points[other]!, points[index]!)) >= reach) return other;
  return 0;
}

/** 📐️ The interior samples where the stroke turns sharper than the corner angle across `reach`, one per neighbourhood. */
export function strokeCorners(points: Point[], reach: number): number[] {
  const turns: [number, number][] = [];
  for (let index = 1; index < points.length - 1; index++) {
    const incoming = sub(points[index]!, points[behind(points, index, reach)]!), outgoing = sub(points[ahead(points, index, reach)]!, points[index]!);
    if (length(incoming) < reach / 2 || length(outgoing) < reach / 2) continue;
    const angle = Math.acos(Math.min(1, Math.max(-1, dot(unit(incoming), unit(outgoing)))));
    if (angle > STROKE_CORNER_ANGLE) turns.push([index, angle]);
  }
  const corners: number[] = [];
  for (const [index] of turns.sort((a, b) => b[1] - a[1] || a[0] - b[0])) if (corners.every(other => length(sub(points[other]!, points[index]!)) >= reach)) corners.push(index);
  return corners.sort((a, b) => a - b);
}

/** 📍️ The point of a cubic at `t`. */
export function curvePoint(curve: Curve, t: number): Point {
  const u = 1 - t, weights = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
  return curve.reduce<Point>((sum, point, index) => add(sum, scale(point, weights[index]!)), [0, 0]);
}

function newton(curve: Curve, point: Point, t: number): number {
  const u = 1 - t;
  const first = [0, 1, 2].map(i => scale(sub(curve[i + 1]!, curve[i]!), 3));
  const second = [0, 1].map(i => scale(sub(first[i + 1]!, first[i]!), 2));
  const offset = sub(curvePoint(curve, t), point);
  const slope = add(add(scale(first[0]!, u * u), scale(first[1]!, 2 * u * t)), scale(first[2]!, t * t));
  const bend = add(scale(second[0]!, u), scale(second[1]!, t));
  const denominator = dot(slope, slope) + dot(offset, bend);
  return Math.abs(denominator) < 1e-12 ? t : Math.min(1, Math.max(0, t - dot(offset, slope) / denominator));
}

function solve(points: Point[], parameters: number[], start: Point, end: Point): Curve {
  const first = points[0]!, last = points[points.length - 1]!;
  let c00 = 0, c01 = 0, c11 = 0, x0 = 0, x1 = 0;
  points.forEach((point, index) => {
    const t = parameters[index]!, u = 1 - t;
    const a = scale(start, 3 * u * u * t), b = scale(end, 3 * u * t * t);
    const rest = sub(point, add(scale(first, u * u * u + 3 * u * u * t), scale(last, 3 * u * t * t + t * t * t)));
    c00 += dot(a, a); c01 += dot(a, b); c11 += dot(b, b); x0 += dot(a, rest); x1 += dot(b, rest);
  });
  const determinant = c00 * c11 - c01 * c01, chord = length(sub(last, first));
  let total = 0;
  for (let index = 1; index < points.length; index++) total += length(sub(points[index]!, points[index - 1]!));
  let left = 0, right = 0;
  if (Math.abs(determinant) >= 1e-12) { left = (x0 * c11 - x1 * c01) / determinant; right = (c00 * x1 - c01 * x0) / determinant; }
  if (left < chord * 1e-6 || right < chord * 1e-6 || left > total || right > total) left = right = chord / 3;
  return [first, add(first, scale(start, left)), add(last, scale(end, right)), last];
}

function worst(points: Point[], parameters: number[], curve: Curve): [number, number] {
  let error = 0, split = Math.floor(points.length / 2);
  for (let index = 1; index < points.length - 1; index++) {
    const distance = length(sub(curvePoint(curve, parameters[index]!), points[index]!));
    if (distance > error) { error = distance; split = index; }
  }
  return [error, split];
}

function fitRun(points: Point[], start: Point, end: Point, tolerance: number, curves: Curve[]): void {
  const work: [number, number, Point, Point][] = [[0, points.length - 1, start, end]];
  while (work.length > 0) {
    const [first, last, out, back] = work.pop()!;
    const run = points.slice(first, last + 1);
    let parameters = [0];
    for (let index = 1; index < run.length; index++) parameters.push(parameters[index - 1]! + length(sub(run[index]!, run[index - 1]!)));
    const total = parameters[run.length - 1]!;
    parameters = parameters.map(value => value / total);
    let curve = solve(run, parameters, out, back);
    let [error, split] = worst(run, parameters, curve);
    for (let iteration = 0; iteration < 8; iteration++) {
      if (error <= tolerance || error > tolerance * 4) break;
      parameters = parameters.map((value, index) => newton(curve, run[index]!, value));
      curve = solve(run, parameters, out, back);
      [error, split] = worst(run, parameters, curve);
    }
    if (error <= tolerance || run.length < 3) { curves.push(curve); continue; }
    const at = first + Math.min(run.length - 2, Math.max(1, split));
    let tangent = unit(sub(points[at - 1]!, points[at + 1]!));
    if (tangent[0] === 0 && tangent[1] === 0) tangent = unit(sub(points[at - 1]!, points[at]!));
    work.push([at, last, scale(tangent, -1), back], [first, at, out, tangent]);
  }
}

function fitRuns(points: Point[], corners: number[], start: Point | null, end: Point | null, tolerance: number, curves: Curve[]): void {
  const bounds = [0, ...corners.filter(corner => corner > 0 && corner < points.length - 1), points.length - 1];
  for (let index = 0; index + 1 < bounds.length; index++) {
    const run = points.slice(bounds[index]!, bounds[index + 1]! + 1);
    const out = (index === 0 ? start : null) ?? unit(sub(run[ahead(run, 0, tolerance)]!, run[0]!));
    const back = (index + 2 === bounds.length ? end : null) ?? unit(sub(run[behind(run, run.length - 1, tolerance)]!, run[run.length - 1]!));
    fitRun(run, out, back, tolerance, curves);
  }
}

/** 📏️ Whether `point` lies within `limit` of any of `curves`, each measured over a fine polyline. */
function near(point: Point, curves: Curve[], limit: number): boolean {
  return curves.some(curve => {
    if ([0, 1].some(axis => curve.every(control => control[axis]! < point[axis]! - limit) || curve.every(control => control[axis]! > point[axis]! + limit))) return false;
    let from = curve[0];
    for (let step = 1; step <= 32; step++) {
      const to = curvePoint(curve, step / 32), edge = sub(to, from);
      const at = dot(edge, edge) > 0 ? Math.min(1, Math.max(0, dot(sub(point, from), edge) / dot(edge, edge))) : 0;
      if (length(sub(point, add(from, scale(edge, at)))) <= limit) return true;
      from = to;
    }
    return false;
  });
}

/** ✍️ One freehand stroke: frozen curves plus the unfitted window. */
export class StrokeFitter {
  readonly pending: Point[] = [];
  readonly curves: Curve[] = [];
  private readonly tolerance: number;
  private carried: Point | null = null;
  private travelled = 0;

  constructor(tolerance: number) {
    this.tolerance = Number.isFinite(tolerance) && tolerance > 0 ? tolerance : 1;
  }

  private get reach(): number {
    return this.tolerance * 2 ** Math.min(30, Math.floor(this.curves.length / STROKE_CURVE_CAPACITY));
  }

  /** ➕️ Records one pointer sample. */
  push(point: Point): void {
    if (!point.every(Number.isFinite)) return;
    const last = this.pending[this.pending.length - 1];
    if (last) {
      const step = length(sub(point, last));
      if (step < this.reach * 0.25) return;
      this.travelled += step;
    }
    this.pending.push(point);
    if (this.pending.length >= STROKE_WINDOW) this.freeze();
  }

  /** 🏁️ Records the release sample, which the stroke reaches exactly even when it barely moved. */
  end(point: Point): void {
    const reach = this.reach * 0.25, last = this.pending[this.pending.length - 1];
    if (this.pending.length > 1 && last && point.every(Number.isFinite) && length(sub(point, last)) < reach) this.pending[this.pending.length - 1] = point;
    else this.push(point);
  }

  private freeze(): void {
    const reach = this.reach;
    const corners = strokeCorners(this.pending, reach * 4);
    const corner = [...corners].reverse().find(index => index >= STROKE_WINDOW / 4 && index <= STROKE_CUT);
    const cut = corner ?? STROKE_CUT;
    const smooth = corner === undefined ? unit(sub(this.pending[behind(this.pending, cut, reach)]!, this.pending[ahead(this.pending, cut, reach)]!)) : null;
    fitRuns(this.pending.slice(0, cut + 1), corners, this.carried, smooth, reach * 0.75, this.curves);
    this.carried = smooth ? scale(smooth, -1) : null;
    this.pending.splice(0, cut);
  }

  /** 🪡️ All curves of the stroke when its first `kept` unfitted samples end it, returning to `start` when `closed`. */
  private seal(kept: number, start: Point, closed: boolean): Curve[] {
    const reach = this.reach, pending = this.pending.slice(0, kept), curves = [...this.curves];
    let out = this.carried, back: Point | null = null;
    if (closed) {
      if (length(sub(pending[pending.length - 1]!, start)) > 0) pending.push(start);
      if (pending.length > 2) {
        const first = curves[0] ? unit(sub(curves[0][1], curves[0][0])) : unit(sub(pending[ahead(pending, 0, reach)]!, start));
        const previous = pending[behind(pending, pending.length - 1, reach)]!;
        if (dot(unit(sub(start, previous)), first) > Math.cos(STROKE_CORNER_ANGLE)) {
          const tangent = curves.length === 0 ? unit(sub(pending[ahead(pending, 0, reach)]!, previous)) : first;
          back = scale(tangent, -1);
          if (curves.length === 0) out = tangent;
        }
      }
    }
    if (pending.length > 1) fitRuns(pending, strokeCorners(pending, reach * 4), out, back, reach * 0.75, curves);
    return curves;
  }

  /** 🏁️ The fitted path, closed when the release lies within `closeRadius` of the press; `null` for a mere click. Closing
   *  drops the overshoot past the start only as far as the closed path still covers it. */
  finish(closeRadius: number): PathSegment[] | null {
    if (this.travelled < this.tolerance * 2 || this.pending.length === 0) return null;
    const reach = this.reach;
    const start = this.curves[0]?.[0] ?? this.pending[0]!;
    const closed = this.travelled > closeRadius * 4 && length(sub(this.pending[this.pending.length - 1]!, start)) <= closeRadius;
    const first = this.curves[0] ? unit(sub(this.curves[0][1], this.curves[0][0])) : unit(sub(this.pending[ahead(this.pending, 0, reach)]!, start));
    const kept = (radius: number) => {
      let count = this.pending.length;
      while (closed && count > 1) {
        const offset = sub(this.pending[count - 1]!, start);
        if (length(offset) > radius || dot(offset, first) < 0) break;
        count -= 1;
      }
      return count;
    };
    const trimmed = kept(closeRadius);
    let curves = this.seal(trimmed, start, closed);
    if (!this.pending.slice(trimmed).every(point => near(point, curves, reach * 0.75))) curves = this.seal(kept(Math.min(closeRadius, reach * 0.75)), start, closed);
    const segments: PathSegment[] = [{ kind: "move", to: start }, ...curves.map(curve => ({ kind: "cubic", ctrl1: curve[1], ctrl2: curve[2], to: curve[3] }) as PathSegment)];
    if (closed) segments.push({ kind: "close" });
    return segments.length > 1 ? segments : null;
  }
}

/** 〰️ Fits a whole stroke at once, sample by sample. */
export function fitStroke(samples: Point[], tolerance: number, closeRadius: number): PathSegment[] | null {
  const fitter = new StrokeFitter(tolerance);
  for (const sample of samples) fitter.push(sample);
  return fitter.finish(closeRadius);
}

export const RING_CORNER_ANGLE = Math.PI / 6;
export const RING_SPAN_SAMPLES = 512;
const RING_EDGE_SAMPLES = 64;

/** 🧵️ One bounded piece of a closed contour, between corners, straight edges or the sample cap. */
export interface RingSpan { ring: number; points: Point[]; out: Point; back: Point; straight: boolean }

const samples = (a: Point, b: Point, tolerance: number) => Math.min(RING_EDGE_SAMPLES, Math.max(1, Math.ceil(length(sub(b, a)) / (tolerance * 2))));

/** ✂️ Cuts closed contours into spans; straight edges and corners of the input survive exactly. */
export function ringSpans(rings: readonly (readonly Readonly<Point>[])[], tolerance: number): RingSpan[] {
  const spans: RingSpan[] = [];
  rings.forEach((source, ring) => {
    const points = source.filter((point, index) => index === 0 || point[0] !== source[index - 1]![0] || point[1] !== source[index - 1]![1]).map(point => [...point] as Point);
    while (points.length > 1 && points[0]![0] === points[points.length - 1]![0] && points[0]![1] === points[points.length - 1]![1]) points.pop();
    const count = points.length;
    if (count < 3) return;
    const edge = (index: number) => sub(points[(index + 1) % count]!, points[index % count]!);
    const size = (index: number) => length(edge(index));
    const long = (index: number) => size(index) > tolerance * 8 && size(index) > 4 * Math.min(size(index + count - 1), size(index + 1));
    const corner = (index: number) => dot(unit(edge(index + count - 1)), unit(edge(index))) < Math.cos(RING_CORNER_ANGLE);
    const breaks = (index: number) => corner(index) || long(index) || long(index + count - 1);
    const tangent = (vertex: number, own: number): Point => corner(vertex) ? unit(edge(own)) : long(vertex + count - 1) ? unit(edge(vertex + count - 1)) : long(vertex) ? unit(edge(vertex)) : unit(add(unit(edge(vertex + count - 1)), unit(edge(vertex))));
    let start = 0;
    while (start < count && !breaks(start)) start++;
    if (start === count) start = 0;
    for (let at = 0; at < count;) {
      const first = (start + at) % count;
      let edges = 1, total = samples(points[first]!, points[(first + 1) % count]!, tolerance);
      while (!long(first) && at + edges < count) {
        const next = (first + edges) % count;
        const added = samples(points[next]!, points[(next + 1) % count]!, tolerance);
        if (breaks(next) || total + added > RING_SPAN_SAMPLES) break;
        total += added;
        edges++;
      }
      const end = (first + edges) % count;
      spans.push({ ring, points: Array.from({ length: edges + 1 }, (_, offset) => points[(first + offset) % count]!), out: tangent(first, first), back: scale(tangent(end, end + count - 1), -1), straight: edges === 1 && (long(first) || corner(first) && corner(end)) });
      at += edges;
    }
  });
  return spans;
}

function flat(curve: Curve, tolerance: number): boolean {
  const chord = sub(curve[3], curve[0]);
  return [curve[1], curve[2]].every(control => {
    const at = dot(chord, chord) > 0 ? Math.min(1, Math.max(0, dot(sub(control, curve[0]), chord) / dot(chord, chord))) : 0;
    return length(sub(control, add(curve[0], scale(chord, at)))) <= tolerance;
  });
}

/** 〰️ Fits one span within `tolerance`; flat pieces come out as lines. */
export function fitSpan(span: RingSpan, tolerance: number): PathSegment[] {
  if (span.straight) return [{ kind: "line", to: span.points[span.points.length - 1]! } as PathSegment];
  const dense: Point[] = [span.points[0]!];
  for (let index = 1; index < span.points.length; index++) {
    const from = span.points[index - 1]!, to = span.points[index]!, steps = samples(from, to, tolerance);
    for (let step = 1; step <= steps; step++) dense.push(add(from, scale(sub(to, from), step / steps)));
  }
  const curves: Curve[] = [];
  fitRun(dense, span.out, span.back, tolerance, curves);
  return curves.map(curve => (flat(curve, tolerance) ? { kind: "line", to: curve[3] } : { kind: "cubic", ctrl1: curve[1], ctrl2: curve[2], to: curve[3] }) as PathSegment);
}

/** 🧩️ Joins fitted spans back into closed contours. */
export function assembleRings(spans: readonly RingSpan[], fitted: readonly PathSegment[][]): PathSegment[] {
  const output: PathSegment[] = [];
  let start: Point = [0, 0];
  spans.forEach((span, index) => {
    if (index === 0 || spans[index - 1]!.ring !== span.ring) {
      start = span.points[0]!;
      output.push({ kind: "move", to: start } as PathSegment);
    }
    output.push(...fitted[index]!);
    if (spans[index + 1]?.ring !== span.ring) {
      const last = output[output.length - 1];
      if (last?.kind === "line" && last.to[0] === start[0] && last.to[1] === start[1]) output.pop();
      output.push({ kind: "close" } as PathSegment);
    }
  });
  return output;
}

/** ⭕️ Fits every closed contour at once. */
export function fitRings(rings: readonly (readonly Readonly<Point>[])[], tolerance: number): PathSegment[] {
  const spans = ringSpans(rings, tolerance);
  return assembleRings(spans, spans.map(span => fitSpan(span, tolerance)));
}

export const SIMPLIFY_RUN_SEGMENTS = 64;
const SIMPLIFY_CURVE_SAMPLES = 24;

/** 🧵️ Corner-free consecutive segments starting at `start`; a `move` or `close` is a run of its own. */
export interface PathRun { start: Point; segments: PathSegment[] }

function controls(start: Point, segment: PathSegment): Point[] | null {
  if (segment.kind === "quad") return [start, segment.ctrl as Point, segment.to as Point];
  if (segment.kind === "cubic") return [start, segment.ctrl1 as Point, segment.ctrl2 as Point, segment.to as Point];
  return segment.kind === "move" || segment.kind === "close" ? null : [start, segment.to as Point];
}

const leaving = (points: Point[]): Point => unit(points.map(point => sub(point, points[0]!)).find(edge => length(edge) > 0) ?? [0, 0]);
const arriving = (points: Point[]): Point => unit([...points].reverse().map(point => sub(points.at(-1)!, point)).find(edge => length(edge) > 0) ?? [0, 0]);

/** ✂️ Splits `segments` at corners sharper than `RING_CORNER_ANGLE` and at the run capacity. */
export function pathRuns(segments: readonly PathSegment[]): PathRun[] {
  const runs: PathRun[] = [];
  let at: Point = [0, 0], start: Point = [0, 0], heading: Point = [0, 0], open = false;
  for (const segment of segments) {
    const points = controls(at, segment);
    if (!points) {
      runs.push({ start: at, segments: [segment] });
      if (segment.kind === "move") start = segment.to as Point;
      at = start;
      open = false;
      continue;
    }
    const last = runs.at(-1);
    if (open && dot(heading, leaving(points)) >= Math.cos(RING_CORNER_ANGLE) && last!.segments.length < SIMPLIFY_RUN_SEGMENTS) last!.segments.push(segment);
    else runs.push({ start: at, segments: [segment] });
    heading = arriving(points);
    at = points.at(-1)!;
    open = true;
  }
  return runs;
}

/** 📉️ Refits one run within `tolerance`; the authored segments stay unless the fit needs fewer of them. */
export function simplifyRun(run: PathRun, tolerance: number): PathSegment[] {
  if (run.segments.length < 2 || !(tolerance > 0)) return run.segments;
  const dense: Point[] = [run.start];
  let at = run.start, out: Point | null = null, back: Point = [0, 0];
  for (const segment of run.segments) {
    const points = controls(at, segment);
    if (!points) return run.segments;
    out ??= leaving(points);
    back = scale(arriving(points), -1);
    at = points.at(-1)!;
    const steps = points.length === 2 ? samples(points[0]!, points[1]!, tolerance) : SIMPLIFY_CURVE_SAMPLES;
    for (let step = 1; step <= steps; step++) {
      const level = [...points];
      for (let remaining = level.length - 1; remaining > 0; remaining--) for (let index = 0; index < remaining; index++) level[index] = add(level[index]!, scale(sub(level[index + 1]!, level[index]!), step / steps));
      const last = dense.at(-1)!;
      if (level[0]![0] !== last[0] || level[0]![1] !== last[1]) dense.push(level[0]!);
    }
  }
  if (dense.length < 2) return run.segments;
  const curves: Curve[] = [];
  fitRun(dense, out ?? [0, 0], back, tolerance, curves);
  if (curves.length >= run.segments.length) return run.segments;
  return curves.map(curve => flat(curve, tolerance * 0.25) ? { kind: "line", to: curve[3] } : { kind: "cubic", ctrl1: curve[1], ctrl2: curve[2], to: curve[3] });
}

/** 📉️ Simplifies every run of a path (arcs already converted to curves). */
export function simplifyPath(segments: readonly PathSegment[], tolerance: number): PathSegment[] {
  return pathRuns(segments).flatMap(run => simplifyRun(run, tolerance));
}
