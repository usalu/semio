/** ↔️ One-sided offset of open paths as open paths; twin of the Rust module. A positive distance lies on the right of travel on screen. */
import type { PathGeometrySegment as Segment } from "../../🟦️.ts";
import type { Point } from "../🟦️.ts";
import { contours } from "../🪡️contours/🟦️.ts";
import { editPath } from "../✏️editing/🟦️.ts";

export type ParallelJoin = "miter" | "round" | "bevel";
export const PARALLEL_POINT_CAPACITY = 8192;
const MITER_LIMIT = 4;
const MAX_DEPTH = 12;
const SAME = 1e-9;
const STRAIGHT = 1e-6;

interface Sample { p: Point; t: Point }
interface Track { source: Point[]; raw: Point[]; clearance: number[]; runs: Point[][]; reachesEnd: boolean }
type Curve = [Point, Point, Point, Point];

const span = (a: Point, b: Point) => Math.hypot(b[0] - a[0], b[1] - a[1]);
const lerp = (a: Point, b: Point, t: number): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
const unit = (a: Point, b: Point): Point | null => { const length = span(a, b); return length > SAME ? [(b[0] - a[0]) / length, (b[1] - a[1]) / length] : null; };
const reach = (p: Point, t: Point, h: number): Point => [p[0] - t[1] * h, p[1] + t[0] * h];

function toSegment(point: Point, a: Point, b: Point): number {
  const x = b[0] - a[0], y = b[1] - a[1], square = x * x + y * y;
  const along = square > 0 ? Math.min(1, Math.max(0, ((point[0] - a[0]) * x + (point[1] - a[1]) * y) / square)) : 0;
  return span([a[0] + x * along, a[1] + y * along], point);
}

function entry([a, b, c, d]: Curve, t: number): Sample {
  const u = 1 - t;
  const axes = [0, 1] as const;
  const p = axes.map(k => u * u * u * a[k] + 3 * u * u * t * b[k] + 3 * u * t * t * c[k] + t * t * t * d[k]) as Point;
  const rate = axes.map(k => u * u * (b[k] - a[k]) + 2 * u * t * (c[k] - b[k]) + t * t * (d[k] - c[k])) as Point;
  const near = axes.map(k => (t < 0.5 ? c[k] - a[k] : d[k] - b[k])) as Point;
  return { p, t: unit([0, 0], rate) ?? unit([0, 0], near) ?? unit(a, d) ?? [1, 0] };
}

function split(curve: Curve, from: [number, Sample], to: [number, Sample], depth: number, distance: number, tolerance: number, out: Sample[]): void {
  const a = from[1], b = to[1];
  const flat = depth >= MAX_DEPTH || out.length >= PARALLEL_POINT_CAPACITY || [0.25, 0.5, 0.75].every(share => {
    const inner = entry(curve, from[0] + (to[0] - from[0]) * share);
    return toSegment(inner.p, a.p, b.p) <= tolerance && toSegment(reach(inner.p, inner.t, distance), reach(a.p, a.t, distance), reach(b.p, b.t, distance)) <= tolerance;
  });
  if (flat) { out.push(b); return; }
  const at = (from[0] + to[0]) / 2, middle: [number, Sample] = [at, entry(curve, at)];
  split(curve, from, middle, depth + 1, distance, tolerance, out);
  split(curve, middle, to, depth + 1, distance, tolerance, out);
}

function sampled(start: Point, edges: readonly Segment[], distance: number, tolerance: number): Sample[] {
  const out: Sample[] = [];
  let pen = start;
  const curved = (curve: Curve) => {
    if (curve.every(p => span(p, curve[0]) <= SAME)) return;
    out.push(entry(curve, 0));
    for (let quarter = 0; quarter < 4; quarter++) split(curve, [quarter / 4, entry(curve, quarter / 4)], [(quarter + 1) / 4, entry(curve, (quarter + 1) / 4)], 0, distance, tolerance, out);
  };
  const line = (to: Point) => { const t = unit(pen, to); if (t) out.push({ p: pen, t }, { p: to, t }); };
  for (const edge of edges) {
    if (edge.kind === "line") line(edge.to);
    else if (edge.kind === "quad") curved([pen, lerp(pen, edge.ctrl, 2 / 3), lerp(edge.to, edge.ctrl, 2 / 3), edge.to]);
    else if (edge.kind === "cubic") curved([pen, edge.ctrl1, edge.ctrl2, edge.to]);
    else if (edge.kind === "arc") for (const part of editPath([{ kind: "move", to: pen }, edge], { kind: "convert", index: 1, target: "cubic" }).slice(1)) {
      if (part.kind === "cubic") { curved([pen, part.ctrl1, part.ctrl2, part.to]); pen = part.to; }
      else if (part.kind === "line") { line(part.to); pen = part.to; }
    }
    if (edge.kind !== "close") pen = edge.to;
  }
  return out;
}

function rawTrack(samples: readonly Sample[], distance: number, join: ParallelJoin, tolerance: number, slack: number): Track {
  const corners: { p: Point; into: Point; out: Point }[] = [];
  for (const sample of samples) {
    const last = corners.at(-1);
    if (last && span(last.p, sample.p) <= SAME) last.out = sample.t; else corners.push({ p: sample.p, into: sample.t, out: sample.t });
  }
  const size = Math.abs(distance), full = size - slack, count = corners.length;
  const track: Track = { source: corners.map(corner => corner.p), raw: [], clearance: [], runs: [], reachesEnd: false };
  const add = (p: Point, clearance: number) => { if (track.raw.length) track.clearance.push(clearance); track.raw.push(p); };
  corners.forEach((corner, index) => {
    const p = corner.p;
    const into = index === 0 ? corner.out : corner.into, out = index > 0 && index + 1 === count ? corner.into : corner.out;
    const a = reach(p, into, distance), b = reach(p, out, distance);
    const cross = into[0] * out[1] - into[1] * out[0], dot = into[0] * out[0] + into[1] * out[1], reversal = dot < -1 + STRAIGHT;
    if (Math.abs(cross) < STRAIGHT && dot > 0) { add(a, full); return; }
    const miter: Point = [p[0] - (into[1] + out[1]) * distance / (1 + dot), p[1] + (into[0] + out[0]) * distance / (1 + dot)];
    if (!reversal && cross * distance > 0) {
      const overshoot = size * Math.tan(Math.abs(Math.atan2(cross, dot)) / 2);
      const room = Math.min(span(corners[index - 1]!.p, p), span(p, corners[index + 1]!.p)) / 2;
      if (overshoot <= room) add(miter, full); else { add(a, full); add(b, full); }
    } else if (join === "round" && size > 0) {
      const sweep = reversal ? -Math.PI * Math.sign(distance) : Math.atan2(cross, dot), start = Math.atan2(a[1] - p[1], a[0] - p[0]);
      const wanted = Math.ceil(Math.abs(sweep) / (2 * Math.acos(Math.max(-1, 1 - tolerance / size))));
      const steps = Number.isNaN(wanted) ? 1 : Math.min(1024, Math.max(1, wanted));
      for (let step = 0; step <= steps; step++) { const angle = start + sweep * step / steps; add([p[0] + size * Math.cos(angle), p[1] + size * Math.sin(angle)], full); }
    } else if (join === "miter" && !reversal && Math.sqrt(2 / (1 + dot)) <= MITER_LIMIT) {
      add(a, full); add(miter, full); add(b, full);
    } else {
      add(a, full); add(b, size * Math.sqrt(Math.max(0, 1 + dot) / 2) - slack);
    }
  });
  return track;
}

function inside(p0: Point, p1: Point, a: Point, b: Point, radius: number): [number, number] | null {
  for (const k of [0, 1] as const) if (Math.max(p0[k], p1[k]) < Math.min(a[k], b[k]) - radius || Math.min(p0[k], p1[k]) > Math.max(a[k], b[k]) + radius) return null;
  const d = [p1[0] - p0[0], p1[1] - p0[1]] as const;
  let range: [number, number] | null = null;
  const add = (low: number, high: number) => {
    const l = Math.max(0, low), h = Math.min(1, high);
    if (l < h) range = range ? [Math.min(range[0], l), Math.max(range[1], h)] : [l, h];
  };
  for (const center of [a, b]) {
    const q = [p0[0] - center[0], p0[1] - center[1]] as const;
    const square = d[0] * d[0] + d[1] * d[1], half = d[0] * q[0] + d[1] * q[1], rest = q[0] * q[0] + q[1] * q[1] - radius * radius, discriminant = half * half - square * rest;
    if (square > 0 && discriminant > 0) add((-half - Math.sqrt(discriminant)) / square, (-half + Math.sqrt(discriminant)) / square);
  }
  const e = unit(a, b);
  if (!e) return null;
  const clip = (value: number, rate: number, min: number, max: number): [number, number] | null => {
    if (Math.abs(rate) < 1e-15) return value > min && value < max ? [-Infinity, Infinity] : null;
    const x = (min - value) / rate, y = (max - value) / rate;
    return [Math.min(x, y), Math.max(x, y)];
  };
  const q = [p0[0] - a[0], p0[1] - a[1]] as const;
  const along = clip(q[0] * e[0] + q[1] * e[1], d[0] * e[0] + d[1] * e[1], 0, span(a, b)), across = clip(q[1] * e[0] - q[0] * e[1], d[1] * e[0] - d[0] * e[1], -radius, radius);
  if (along && across) add(Math.max(along[0], across[0]), Math.min(along[1], across[1]));
  return range;
}

function keep(track: Track, edge: number): void {
  const p0 = track.raw[edge]!, p1 = track.raw[edge + 1]!, radius = track.clearance[edge]!;
  const blocked: [number, number][] = [];
  if (radius > 0) for (let k = 1; k < track.source.length; k++) { const hit = inside(p0, p1, track.source[k - 1]!, track.source[k]!, radius); if (hit) blocked.push(hit); }
  blocked.sort((a, b) => a[0] - b[0]);
  blocked.push([1, 1]);
  let from = 0, reachesEnd = false;
  for (const [low, high] of blocked) {
    if (low - from > 1e-12) {
      const a = lerp(p0, p1, from), b = lerp(p0, p1, low), run = track.runs.at(-1);
      if (run && track.reachesEnd && from <= 1e-12) run.push(b); else track.runs.push([a, b]);
      reachesEnd = low >= 1 - 1e-12;
    }
    from = Math.max(from, high);
  }
  track.reachesEnd = reachesEnd;
}

function meet(a: Point, b: Point, c: Point, d: Point, slack: number): Point | null {
  const r = [b[0] - a[0], b[1] - a[1]] as const, s = [d[0] - c[0], d[1] - c[1]] as const, denominator = r[0] * s[1] - r[1] * s[0];
  const long = span(a, b), short = span(c, d);
  if (Math.abs(denominator) <= 1e-12 * long * short) return toSegment(c, a, b) <= slack ? c : null;
  const q = [c[0] - a[0], c[1] - a[1]] as const, t = (q[0] * s[1] - q[1] * s[0]) / denominator, u = (q[0] * r[1] - q[1] * r[0]) / denominator;
  const within = (value: number, length: number) => value >= -1e-9 - SAME / length && value <= 1 + 1e-9 + SAME / length;
  return within(t, long) && within(u, short) ? lerp(a, b, Math.min(1, Math.max(0, t))) : null;
}

/** 🫂️ Whether cutting at `x` loses no shape: all that goes away is tiny or still lies along what stays. */
function harmless(out: readonly Point[], run: readonly Point[], i: number, j: number, x: Point, slack: number): boolean {
  const tail = [x, ...out.slice(i + 1)], head = [...run.slice(0, j + 1), x];
  const length = (points: readonly Point[]) => points.slice(1).reduce((sum, p, k) => sum + span(points[k]!, p), 0);
  if (length(tail) + length(head) <= 8 * slack) return true;
  const kept = [...out.slice(0, i + 1), x, ...run.slice(j + 1)];
  const covered = (p: Point) => kept.some((to, k) => k > 0 && toSegment(p, kept[k - 1]!, to) <= 4 * slack);
  return [tail, head].every(removed => removed.every((to, k) => k === 0 || [0, 1, 2, 3, 4].every(step => covered(lerp(removed[k - 1]!, to, step / 4)))));
}

function stitch(pieces: Point[][], run: Point[], limit: number, slack: number): void {
  const out = pieces.at(-1);
  if (!out) { pieces.push(run); return; }
  let best: { cost: number; i: number; j: number; x: Point } | null = null;
  let back = 0;
  for (let i = out.length - 2; i >= 0 && back <= limit; i--) {
    let forward = 0;
    for (let j = 0; j + 1 < run.length && forward <= limit; j++) {
      const x = meet(out[i]!, out[i + 1]!, run[j]!, run[j + 1]!, slack);
      if (x) {
        const cost = back + span(x, out[i + 1]!) + forward + span(run[j]!, x);
        if ((!best || cost < best.cost) && harmless(out, run, i, j, x, slack)) best = { cost, i, j, x };
      }
      forward += span(run[j]!, run[j + 1]!);
    }
    back += span(out[i]!, out[i + 1]!);
  }
  if (best) { out.length = best.i + 1; out.push(best.x); for (const p of run.slice(best.j + 1)) out.push(p); }
  else if (span(out.at(-1)!, run[0]!) <= slack * 4) for (const p of run) out.push(p);
  else pieces.push(run);
}

function tidy(points: readonly Point[]): Point[] {
  const output: Point[] = [];
  for (const p of points) {
    if (output.length && span(output.at(-1)!, p) <= SAME) continue;
    while (output.length > 1) {
      const u = unit(output.at(-2)!, output.at(-1)!), v = unit(output.at(-1)!, p);
      if (!u || !v || Math.abs(u[0] * v[1] - u[1] * v[0]) > 1e-9 || u[0] * v[0] + u[1] * v[1] < 0) break;
      output.pop();
    }
    output.push(p);
  }
  return output;
}

function valid(segment: Segment): boolean {
  const finite = Object.values(segment).every(value => (Array.isArray(value) ? value.every(Number.isFinite) : typeof value !== "number" || Number.isFinite(value)));
  return finite && (segment.kind !== "arc" || (segment.rx >= 0 && segment.ry >= 0));
}

/** ⏱️ The offset as bounded turns over its raw edges. */
export class ParallelJob {
  private readonly tracks: Track[] = [];
  private track = 0;
  private edge = 0;
  private done = 0;
  private readonly total: number;
  private readonly limit: number;
  private readonly slack: number;
  private readonly least: number;

  constructor(segments: readonly Segment[], distance: number, join: ParallelJoin, tolerance: number) {
    let fine = tolerance > 0 && Number.isFinite(tolerance) ? tolerance : 0.02;
    const size = Math.abs(distance);
    if (size > 0) fine = Math.min(fine, size / 8);
    this.slack = 2 * fine;
    this.limit = 4 * size + 4 * this.slack;
    this.least = size > 0 ? 4 * this.slack : 0;
    if (!segments.every(valid)) throw new Error("drawing.path.invalid-path-geometry");
    let points = 0;
    for (const contour of contours(segments)) {
      if (contour.closed || !Number.isFinite(distance)) continue;
      const samples = sampled(contour.start, contour.edges, distance, fine);
      if (!samples.length) continue;
      const track = rawTrack(samples, distance, join, fine, this.slack);
      points += track.raw.length;
      if (points > PARALLEL_POINT_CAPACITY) throw new Error("drawing.path.offset-capacity");
      this.tracks.push(track);
    }
    this.total = this.tracks.reduce((sum, track) => sum + track.clearance.length, 0);
  }

  /** ▶️ Trims up to `edges` raw edges; `true` once all are done. */
  advance(edges: number): boolean {
    for (let budget = edges; budget > 0;) {
      const track = this.tracks[this.track];
      if (!track) break;
      if (this.edge >= track.clearance.length) { this.track++; this.edge = 0; continue; }
      keep(track, this.edge);
      this.edge++; this.done++; budget--;
    }
    return this.done === this.total;
  }

  progress(): [number, number] { return [this.done, this.total]; }

  /** 📤️ One open subpath per connected piece that survived. */
  finish(): Segment[] {
    return this.tracks.flatMap(track => {
      const pieces: Point[][] = [];
      for (const run of track.runs) stitch(pieces, [...run], this.limit, this.slack);
      return pieces;
    }).map(tidy).filter(piece => piece.length > 1 && piece.slice(1).reduce((sum, to, k) => sum + span(piece[k]!, to), 0) > this.least).flatMap(piece => piece.map((to, k): Segment => ({ kind: k === 0 ? "move" : "line", to })));
  }
}

/** ↔️ The whole offset at once. */
export function parallel(segments: readonly Segment[], distance: number, join: ParallelJoin, tolerance: number): Segment[] {
  const job = new ParallelJob(segments, distance, join, tolerance);
  while (!job.advance(64));
  return job.finish();
}
