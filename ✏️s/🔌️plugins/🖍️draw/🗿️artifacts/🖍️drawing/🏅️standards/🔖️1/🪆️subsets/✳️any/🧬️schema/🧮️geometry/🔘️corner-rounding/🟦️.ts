/** 🔘️ Live corners: the rounded outline of a path with a sparse radius list, and the list carried through path edits; twin of the Rust module. */
import type { PathGeometrySegment as Segment } from "../../🟦️.ts";
import { splitCubic, type Point } from "../🟦️.ts";
import { contours } from "../🪡️contours/🟦️.ts";
import { editPath, type PathEdit } from "../✏️editing/🟦️.ts";

/** 🔘️ One rounded anchor, named by the ordinal of the segment ending there; the start of a contour is its move. */
export interface Corner { index: number; radius: number }
export interface Rounding { segments: Segment[]; applied: Corner[] }

type Curve = [Point, Point, Point, Point];
const SAME = 1e-9;
const STRAIGHT = 1e-6;
const ADOPT = 1e-6;
const SAMPLES = 64;

/** ✅️ The error of an invalid persisted list, or `null`: not empty, ordinals strictly ascending and in range, radii finite and not negative. */
export function validateCorners(segments: number, corners: readonly Corner[]): string | null {
  if (!corners.length) return "drawing.document.path-corners-must-ascend-within-the-segments";
  if (!corners.every((corner, k) => Number.isInteger(corner.index) && corner.index >= 0 && corner.index < segments && (k === 0 || corners[k - 1]!.index < corner.index))) return "drawing.document.path-corners-must-ascend-within-the-segments";
  if (!corners.every(corner => Number.isFinite(corner.radius) && corner.radius >= 0)) return "drawing.document.path-corner-radii-must-be-finite-and-non-negative";
  return null;
}

const span = (a: Point, b: Point) => Math.hypot(b[0] - a[0], b[1] - a[1]);
const lerp = (a: Point, b: Point, t: number): Point => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
const straightCurve = (a: Point, b: Point): Curve => [a, lerp(a, b, 1 / 3), lerp(a, b, 2 / 3), b];
const endOf = (segment: Segment): Point | null => (segment.kind === "close" ? null : segment.to);
const bezier = (c: Curve, t: number): Point => {
  const u = 1 - t;
  return [0, 1].map(k => u * u * u * c[0][k]! + 3 * u * u * t * c[1][k]! + 3 * u * t * t * c[2][k]! + t * t * t * c[3][k]!) as Point;
};

class Edge {
  readonly pieces: Curve[] = [];
  readonly lengths: number[] = [0];
  readonly straight: boolean;
  readonly ordinal: number;
  readonly segment: Segment;
  constructor(ordinal: number, from: Point, segment: Segment) {
    this.ordinal = ordinal;
    this.segment = segment;
    if (segment.kind === "line") this.pieces.push(straightCurve(from, segment.to));
    else if (segment.kind === "quad") this.pieces.push([from, lerp(from, segment.ctrl, 2 / 3), lerp(segment.to, segment.ctrl, 2 / 3), segment.to]);
    else if (segment.kind === "cubic") this.pieces.push([from, segment.ctrl1, segment.ctrl2, segment.to]);
    else if (segment.kind === "arc") {
      let pen = from;
      for (const part of editPath([{ kind: "move", to: from }, segment], { kind: "convert", index: 1, target: "cubic" }).slice(1)) {
        if (part.kind === "cubic") this.pieces.push([pen, part.ctrl1, part.ctrl2, part.to]);
        else if (part.kind === "line") this.pieces.push(straightCurve(pen, part.to));
        pen = endOf(part) ?? pen;
      }
    }
    this.straight = segment.kind === "line";
  }
  sample(): void {
    this.lengths.length = 1;
    for (const curve of this.pieces) {
      let last = curve[0];
      for (let step = 1; step <= SAMPLES; step++) {
        const next = bezier(curve, step / SAMPLES);
        this.lengths.push(this.lengths.at(-1)! + span(last, next));
        last = next;
      }
    }
  }
  get extent(): number { return Math.max(0, ...this.pieces.flatMap(curve => curve.map(p => span(this.pieces[0]![0], p)))); }
  get top(): number { return this.pieces.length; }
  get length(): number { return this.lengths.at(-1)!; }
  private piece(u: number): [Curve, number] {
    const index = Math.min(this.pieces.length - 1, Math.max(0, Math.floor(u)));
    return [this.pieces[index]!, Math.min(1, Math.max(0, u - index))];
  }
  at(u: number): Point { const [curve, t] = this.piece(u); return bezier(curve, t); }
  tangent(u: number): Point {
    const [c, t] = this.piece(u), v = 1 - t;
    let d = [0, 1].map(k => v * v * (c[1][k]! - c[0][k]!) + 2 * v * t * (c[2][k]! - c[1][k]!) + t * t * (c[3][k]! - c[2][k]!)) as Point;
    if (Math.hypot(...d) <= SAME) {
      const [a, b] = t < 0.5 ? [bezier(c, t), bezier(c, t + 1e-4)] : [bezier(c, t - 1e-4), bezier(c, t)];
      d = [b[0] - a[0], b[1] - a[1]];
    }
    if (Math.hypot(...d) <= SAME) d = [c[3][0] - c[0][0], c[3][1] - c[0][1]];
    const length = Math.hypot(...d);
    return length > 0 ? [d[0] / length, d[1] / length] : [1, 0];
  }
  distance(u: number): number {
    const x = Math.min(this.top, Math.max(0, u)) * SAMPLES, index = Math.min(this.lengths.length - 2, Math.floor(x));
    return this.lengths[index]! + (this.lengths[index + 1]! - this.lengths[index]!) * (x - index);
  }
  shifted(u: number, offset: number): Point {
    const p = this.at(u), t = this.tangent(u);
    return [p[0] - t[1] * offset, p[1] + t[0] * offset];
  }
  trimmed(from: number, to: number): Curve[] {
    return this.pieces.flatMap((curve, index) => {
      const a = Math.max(0, from - index), b = Math.min(1, to - index);
      if (b - a <= SAME) return [];
      const head = splitCubic(curve, b)![0];
      return [splitCubic(head, a / b)![1]];
    });
  }
}

interface Shape { start: Point; startOrdinal: number; closed: boolean; closing: boolean; edges: Edge[]; aliases: [number, number][] }
interface Fit { radius: number; before: number; after: number; into: number; out: number; center: Point; turn: number }

function shapes(segments: readonly Segment[]): Shape[] | null {
  const output = skeleton(segments);
  for (const shape of output ?? []) for (const edge of shape.edges) edge.sample();
  return output;
}

function skeleton(segments: readonly Segment[]): Shape[] | null {
  const finite = segments.every(segment => Object.values(segment).every(value => Array.isArray(value) ? value.every(Number.isFinite) : typeof value !== "number" || Number.isFinite(value)));
  if (!finite) return null;
  let list;
  try { list = contours(segments); } catch { return null; }
  let ordinal = 0;
  return list.map((contour): Shape => {
    const startOrdinal = ordinal;
    let pen = contour.start;
    const edges: Edge[] = [], aliases: [number, number][] = [[startOrdinal, 0]];
    contour.edges.forEach((segment, offset) => {
      const own = startOrdinal + 1 + offset, edge = new Edge(own, pen, segment);
      pen = endOf(segment) ?? pen;
      if (edge.pieces.length && edge.extent > SAME) edges.push(edge);
      aliases.push([own, edges.length]);
    });
    ordinal = startOrdinal + 1 + contour.edges.length + (contour.closed ? 1 : 0);
    let closing = false;
    if (contour.closed) {
      if (span(pen, contour.start) > SAME) { edges.push(new Edge(ordinal - 1, pen, { kind: "line", to: contour.start })); closing = true; }
      aliases.push([ordinal - 1, 0]);
      const count = Math.max(1, edges.length);
      for (const alias of aliases) alias[1] %= count;
    }
    return { start: contour.start, startOrdinal, closed: contour.closed, closing, edges, aliases };
  });
}

const nameOf = (shape: Shape, vertex: number): number => (vertex === 0 || !shape.edges.length ? shape.startOrdinal : shape.edges[vertex - 1]!.ordinal);

function canonical(list: readonly Shape[], index: number): number | null {
  for (const shape of list) {
    const found = shape.aliases.find(([ordinal]) => ordinal === index);
    if (found) return nameOf(shape, found[1]);
  }
  return null;
}

function turn(shape: Shape, vertex: number): [number, number, number] | null {
  const count = shape.edges.length;
  if (vertex >= count || (!shape.closed && vertex === 0)) return null;
  const a = (vertex + count - 1) % count, into = shape.edges[a]!.tangent(shape.edges[a]!.top), out = shape.edges[vertex]!.tangent(0);
  const cross = into[0] * out[1] - into[1] * out[0], dot = into[0] * out[0] + into[1] * out[1];
  if ((Math.abs(cross) < STRAIGHT && dot > 0) || dot < -1 + STRAIGHT) return null;
  return [a, vertex, Math.atan2(cross, dot)];
}

type Box = [Point, Point];
const bounds = (points: readonly Point[]): Box => points.reduce<Box>(([low, high], p) => [[Math.min(low[0], p[0]), Math.min(low[1], p[1])], [Math.max(high[0], p[0]), Math.max(high[1], p[1])]], [[Infinity, Infinity], [-Infinity, -Infinity]]);
const apart = (a: Box, b: Box): boolean => [0, 1].some(k => a[0][k]! > b[1][k]! + 1e-7 || b[0][k]! > a[1][k]! + 1e-7);

function crossing(a: Point, b: Point, c: Point, d: Point): [number, number] | null {
  if (apart(bounds([a, b]), bounds([c, d]))) return null;
  const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], denominator = r[0]! * s[1]! - r[1]! * s[0]!;
  if (Math.abs(denominator) < 1e-15) return null;
  const q = [c[0] - a[0], c[1] - a[1]], t = (q[0]! * s[1]! - q[1]! * s[0]!) / denominator, u = (q[0]! * r[1]! - q[1]! * r[0]!) / denominator;
  return t >= -1e-9 && t <= 1 + 1e-9 && u >= -1e-9 && u <= 1 + 1e-9 ? [t, u] : null;
}

function tangentCircle(a: Edge, b: Edge, radius: number, angle: number): [number, number, Point] | null {
  const offset = radius * Math.sign(angle);
  if (a.straight && b.straight) {
    const trim = radius * Math.tan(Math.abs(angle) / 2);
    if (trim > a.length + 1e-7 || trim > b.length + 1e-7) return null;
    const u = Math.max(0, 1 - trim / a.length), v = Math.min(1, trim / b.length);
    return [u, v, a.shifted(u, offset)];
  }
  const first = Array.from({ length: SAMPLES + 1 }, (_, i) => a.shifted(a.top * (1 - i / SAMPLES), offset));
  const second = Array.from({ length: SAMPLES + 1 }, (_, j) => b.shifted(b.top * j / SAMPLES, offset));
  const nearSecond = bounds(second);
  if (apart(bounds(first), nearSecond)) return null;
  const reaches = first.slice(1).map((p, i) => !apart(bounds([first[i]!, p]), nearSecond));
  const gap = (u: number, v: number): Point => { const p = a.shifted(u, offset), q = b.shifted(v, offset); return [p[0] - q[0], p[1] - q[1]]; };
  const scale = Math.max(1, radius);
  const refine = (u: number, v: number): [number, number] | null => {
    for (let round = 0; round < 24; round++) {
      const now = gap(u, v), error = Math.hypot(...now);
      if (error <= 1e-9 * scale) break;
      const h = u + 1e-7 > a.top ? -1e-7 : 1e-7, k = v + 1e-7 > b.top ? -1e-7 : 1e-7, du = gap(u + h, v), dv = gap(u, v + k);
      const j00 = (du[0] - now[0]) / h, j10 = (du[1] - now[1]) / h, j01 = (dv[0] - now[0]) / k, j11 = (dv[1] - now[1]) / k;
      const determinant = j00 * j11 - j01 * j10;
      if (Math.abs(determinant) < 1e-12) break;
      const stepU = (now[0] * j11 - j01 * now[1]) / determinant, stepV = (j00 * now[1] - now[0] * j10) / determinant;
      let improved = false;
      for (let halvings = 0, part = 1; halvings < 7 && !improved; halvings++, part /= 2) {
        const x = Math.min(a.top, Math.max(0, u - stepU * part)), y = Math.min(b.top, Math.max(0, v - stepV * part));
        if (Math.hypot(...gap(x, y)) < error) { u = x; v = y; improved = true; }
      }
      if (!improved) break;
    }
    return Math.hypot(...gap(u, v)) <= 1e-6 * scale ? [u, v] : null;
  };
  for (let sum = 0; sum < 2 * SAMPLES - 1; sum++) for (let i = Math.max(0, sum - SAMPLES + 1); i <= Math.min(sum, SAMPLES - 1); i++) {
    if (!reaches[i]) continue;
    const j = sum - i, hit = crossing(first[i]!, first[i + 1]!, second[j]!, second[j + 1]!);
    const solved = hit && refine(a.top * (1 - (i + hit[0]) / SAMPLES), b.top * (j + hit[1]) / SAMPLES);
    if (solved) return [solved[0], solved[1], a.shifted(solved[0], offset)];
  }
  return null;
}

function fit(a: Edge, b: Edge, radius: number, angle: number, limits: [number, number]): Fit | null {
  const attempt = (radius: number): Fit | null => {
    const circle = tangentCircle(a, b, radius, angle);
    if (!circle) return null;
    const [into, out, center] = circle, before = a.length - a.distance(into), after = b.distance(out);
    return before <= limits[0] + 1e-7 && after <= limits[1] + 1e-7 ? { radius, before, after, into, out, center, turn: angle } : null;
  };
  if (a.straight && b.straight) return attempt(Math.min(radius, Math.min(...limits) / Math.tan(Math.abs(angle) / 2)));
  const full = attempt(radius);
  if (full) return full;
  let low = 0, high = radius, best: Fit | null = null;
  for (let round = 0; round < 32; round++) {
    const middle = (low + high) / 2, found = attempt(middle);
    if (found) { best = found; low = middle; } else high = middle;
  }
  return best;
}

const share = (own: number, other: number, length: number) => (own + other <= length ? own : Math.min(own, Math.max(length - other, length / 2)));

function arc(found: Fit, from: Point, to: Point): Segment[] {
  const c = found.center, start = Math.atan2(from[1] - c[1], from[0] - c[0]), radius = found.radius, tau = 2 * Math.PI;
  const raw = Math.atan2(to[1] - c[1], to[0] - c[0]) - start, mod = (x: number) => ((x % tau) + tau) % tau;
  const sweep = found.turn > 0 ? mod(raw) : -mod(-raw);
  const count = Math.max(1, Math.ceil(Math.abs(sweep) / (Math.PI / 2) - 1e-6)), delta = sweep / count, handle = 4 / 3 * Math.tan(delta / 4) * radius;
  return Array.from({ length: count }, (_, step): Segment => {
    const a = start + delta * step, b = start + delta * (step + 1);
    const p: Point = [c[0] + radius * Math.cos(a), c[1] + radius * Math.sin(a)];
    const q: Point = step + 1 === count ? to : [c[0] + radius * Math.cos(b), c[1] + radius * Math.sin(b)];
    return { kind: "cubic", ctrl1: [p[0] - Math.sin(a) * handle, p[1] + Math.cos(a) * handle], ctrl2: [q[0] + Math.sin(b) * handle, q[1] - Math.cos(b) * handle], to: q };
  });
}

function outline(shape: Shape, found: ReadonlyMap<number, Fit>): Segment[] {
  const count = shape.edges.length, start = found.get(0);
  const output: Segment[] = [{ kind: "move", to: start ? shape.edges[0]!.at(start.out) : shape.start }];
  shape.edges.forEach((edge, index) => {
    const from = found.get(index)?.out ?? 0, vertex = shape.closed ? (index + 1) % count : index + 1, corner = found.get(vertex), to = corner?.into ?? edge.top;
    const untouched = from === 0 && to === edge.top, implicit = shape.closing && index + 1 === count;
    if (!(implicit && !corner)) {
      if (untouched && !implicit) output.push(edge.segment);
      else if (edge.distance(to) - edge.distance(from) > 1e-7) {
        if (edge.straight || implicit) output.push({ kind: "line", to: edge.at(to) });
        else for (const curve of edge.trimmed(from, to)) output.push({ kind: "cubic", ctrl1: curve[1], ctrl2: curve[2], to: curve[3] });
      }
    }
    if (corner) output.push(...arc(corner, edge.at(to), shape.edges[vertex]!.at(corner.out)));
  });
  if (shape.closed) output.push({ kind: "close" });
  return output;
}

function vertexPoints(shape: Shape, vertex: number): [Point, Point, Point] {
  const count = shape.edges.length;
  const at = (k: number): Point => (k < count ? shape.edges[k]!.at(0) : shape.edges[count - 1]!.at(shape.edges[count - 1]!.top));
  const step = (k: number) => (shape.closed ? k % count : Math.min(k, count));
  return [at(vertex), at(step(vertex + count - 1)), at(step(vertex + 1))];
}

/** 🧬️ The radii for a path assembled from parts of other paths; each source comes with the matrix into the coordinates of `piece`. */
export function adoptCorners(sources: readonly (readonly [readonly Segment[], readonly Corner[], readonly number[]])[], piece: readonly Segment[]): Corner[] {
  const donors: [[Point, Point, Point], number][] = [];
  for (const [segments, corners, m] of sources) {
    const place = ([x, y]: Point): Point => [m[0]! * x + m[2]! * y + m[4]!, m[1]! * x + m[3]! * y + m[5]!];
    const scale = Math.sqrt(Math.abs(m[0]! * m[3]! - m[1]! * m[2]!));
    const list = shapes(segments);
    if (!list) continue;
    for (const corner of corners) {
      const index = canonical(list, corner.index);
      for (const shape of list) shape.edges.forEach((_, vertex) => { if (nameOf(shape, vertex) === index) donors.push([vertexPoints(shape, vertex).map(place) as [Point, Point, Point], corner.radius * scale]); });
    }
  }
  const matches: [number, number, number][] = [];
  for (const shape of shapes(piece) ?? []) shape.edges.forEach((_, vertex) => {
    if (!turn(shape, vertex)) return;
    const [anchor, before, after] = vertexPoints(shape, vertex);
    donors.forEach(([points], donor) => {
      if (span(points[0], anchor) > ADOPT) return;
      const shared = points.slice(1).filter(p => span(p, before) <= ADOPT || span(p, after) <= ADOPT).length;
      matches.push([2 - Math.min(shared, 2), nameOf(shape, vertex), donor]);
    });
  });
  matches.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]);
  const used = new Set<number>(), output = new Map<number, number>();
  for (const [, index, donor] of matches) if (!used.has(donor) && !output.has(index)) { used.add(donor); output.set(index, donors[donor]![1]); }
  return [...output].sort((a, b) => a[0] - b[0]).map(([index, radius]) => ({ index, radius }));
}

/** 📍️ The anchors that can be rounded. */
export function cornerVertices(segments: readonly Segment[]): number[] {
  return (shapes(segments) ?? []).flatMap(shape => shape.edges.flatMap((_, vertex) => (turn(shape, vertex) ? [nameOf(shape, vertex)] : [])));
}

interface Pending { vertex: number; a: number; b: number; fit: Fit }

/** ⏱️ `roundCorners` as bounded turns: a corner is fitted once against its whole edges and once against its share of them. */
export class RoundingJob {
  private readonly list: Shape[];
  private readonly wanted = new Map<number, number>();
  private readonly segments: readonly Segment[];
  private readonly result: Rounding;
  private shape = 0;
  private cursor = 0;
  private second = false;
  private first = new Map<number, Pending>();
  private fitted = new Map<number, Fit>();
  private done = 0;
  private total = 0;
  private sampling: [number, number] = [0, 0];

  constructor(segments: readonly Segment[], corners: readonly Corner[]) {
    let list = skeleton(segments) ?? [];
    for (const corner of corners) {
      const index = Number.isFinite(corner.radius) && corner.radius > 0 ? canonical(list, corner.index) : null;
      if (index !== null) this.wanted.set(index, corner.radius);
    }
    if (!this.wanted.size) list = [];
    this.list = list;
    this.segments = segments;
    for (const shape of list) for (let vertex = 0; vertex < shape.edges.length; vertex++) if (turn(shape, vertex) && this.wanted.has(nameOf(shape, vertex))) this.total += 2;
    this.result = { segments: list.length ? [] : [...segments], applied: [] };
  }

  get isSampled(): boolean { return this.sampling[0] >= this.list.length; }

  /** 📏️ Samples up to `edges` edges; `true` once all are. */
  sample(edges: number): boolean {
    let budget = edges;
    for (let shape = this.list[this.sampling[0]]; shape; shape = this.list[this.sampling[0]]) {
      const edge = shape.edges[this.sampling[1]];
      if (edge) {
        if (budget === 0) return false;
        budget--;
        edge.sample();
        this.sampling[1]++;
      } else this.sampling = [this.sampling[0] + 1, 0];
    }
    return true;
  }

  /** ▶️ Fits up to `corners` corners; `true` once the outline is complete. */
  advance(corners: number): boolean {
    this.sample(Number.POSITIVE_INFINITY);
    let budget = corners;
    for (let shape = this.list[this.shape]; shape; shape = this.list[this.shape]) {
      const count = shape.edges.length;
      if (!this.second) {
        if (this.cursor >= count) { this.second = true; this.cursor = 0; continue; }
        const vertex = this.cursor, found = turn(shape, vertex), radius = this.wanted.get(nameOf(shape, vertex));
        if (found && radius !== undefined) {
          if (budget === 0) return false;
          budget--;
          this.done++;
          const [a, b, angle] = found, wish = fit(shape.edges[a]!, shape.edges[b]!, radius, angle, [shape.edges[a]!.length, shape.edges[b]!.length]);
          if (wish) this.first.set(vertex, { vertex, a, b, fit: wish }); else this.total--;
        }
        this.cursor++;
        continue;
      }
      const pending = [...this.first.values()][this.cursor];
      if (pending) {
        if (budget === 0) return false;
        budget--;
        this.done++;
        this.cursor++;
        const { vertex, a, b, fit: wish } = pending;
        const previous = this.first.get(a)?.fit.after ?? 0, following = shape.closed || b + 1 < count ? this.first.get((b + 1) % count)?.fit.before ?? 0 : 0;
        const limits: [number, number] = [share(wish.before, previous, shape.edges[a]!.length), share(wish.after, following, shape.edges[b]!.length)];
        const found = fit(shape.edges[a]!, shape.edges[b]!, wish.radius, wish.turn, limits);
        if (found && found.radius > SAME) this.fitted.set(vertex, found);
        continue;
      }
      const next = this.list[this.shape + 1]?.startOrdinal ?? this.segments.length;
      if (!this.fitted.size) this.result.segments.push(...this.segments.slice(shape.startOrdinal, next));
      else {
        for (const [vertex, fitted] of this.fitted) this.result.applied.push({ index: nameOf(shape, vertex), radius: fitted.radius });
        this.result.segments.push(...outline(shape, this.fitted));
      }
      this.first = new Map();
      this.fitted = new Map();
      this.shape++;
      this.cursor = 0;
      this.second = false;
    }
    return true;
  }

  progress(): [number, number] { return [this.done, this.total]; }

  /** 📤️ The outline, after finishing whatever is left. */
  finish(): Rounding {
    while (!this.advance(64));
    this.result.applied.sort((a, b) => a.index - b.index);
    return this.result;
  }
}

/** 🔘️ The rounded outline; contours without an applied corner and invalid paths come back as authored. */
export function roundCorners(segments: readonly Segment[], corners: readonly Corner[]): Rounding {
  return new RoundingJob(segments, corners).finish();
}

type Range = [number, number, boolean];
function ranges(segments: readonly Segment[]): Range[] {
  let at = 0;
  return contours(segments).map(contour => { const start = at; at += 1 + contour.edges.length + (contour.closed ? 1 : 0); return [start, at, contour.closed]; });
}

type Label = number | null;
const numbers = (from: number, to: number): number[] => Array.from({ length: Math.max(0, to - from) }, (_, k) => from + k);
const blanks = (count: number): null[] => Array<null>(Math.max(0, count)).fill(null);

function cutLabels(source: readonly Segment[], names: readonly Label[], anchor: number): Label[] {
  const kept: Label[] = [], extra: Label[] = [], list = contours(source);
  ranges(source).forEach(([start, end, closed], k) => {
    const contour = list[k]!, count = contour.edges.length;
    if (anchor < start || anchor > start + count) { kept.push(...names.slice(start, end)); return; }
    const edges = names.slice(start + 1, start + 1 + count);
    if (closed) {
      const last = contour.edges.length ? endOf(contour.edges.at(-1)!)! : contour.start;
      if (last[0] !== contour.start[0] || last[1] !== contour.start[1]) edges.push(names[start]!);
      else if (edges.length) edges[edges.length - 1] = names[start]!;
    }
    const total = edges.length;
    const piece = (from: number, length: number): Label[] => [null, ...numbers(0, length).map(step => (step + 1 < length ? edges[(from + step) % total]! : null))];
    const local = anchor - start;
    if (closed) kept.push(...piece(local % total, total));
    else { kept.push(...piece(0, local)); extra.push(...piece(local, total - local)); }
  });
  return [...kept, ...extra];
}

function labels(before: readonly Segment[], after: readonly Segment[], edit: PathEdit): Label[] {
  const list = ranges(before), identity: Label[] = numbers(0, before.length), output = [...identity];
  const range = (index: number) => list.find(([start, end]) => index >= start && index < end);
  switch (edit.kind) {
    case "split": output.splice(edit.index, 0, null); return output;
    case "convert": output.splice(edit.index, 0, ...blanks(after.length - before.length)); return output;
    case "delete": {
      const found = range(edit.index);
      if (!found) return output;
      const [start, end, closed] = found, next = before[edit.index + 1];
      if (before[edit.index]!.kind === "move" && !(next && next.kind !== "move" && next.kind !== "close")) output.splice(start, end - start);
      else output.splice(edit.index, 1);
      if (closed && end - start === 3) output.splice(start + 1, 1);
      return output;
    }
    case "deletePoints": {
      const removed = new Set(edit.points.filter(point => point.point === "anchor").map(point => point.index));
      return list.flatMap(([start, end, closed]): Label[] => {
        const kept = numbers(start, end - (closed ? 1 : 0)).filter(index => !removed.has(index));
        return closed && kept.length > 1 ? [...kept, end - 1] : kept;
      });
    }
    case "reverse": return list.flatMap(([start, end, closed]) => [...numbers(start, end - (closed ? 1 : 0)).reverse(), ...(closed ? [end - 1] : [])]);
    case "close": { const found = range(edit.index); if (found && !found[2]) output.splice(found[1], 0, null); return output; }
    case "open": { const found = range(edit.index); if (found && found[2]) output.splice(found[1] - 1, 1); return output; }
    case "node":
    case "nodes": {
      const edited = ranges(after);
      return list.flatMap(([start, end, closed], k): Label[] => [...numbers(start, end - (closed ? 1 : 0)), ...blanks(edited[k]![1] - edited[k]![0] - (end - start)), ...(closed ? [end - 1] : [])]);
    }
    case "join": {
      const a = range(edit.index), b = range(edit.other);
      if (!a || !b) return output;
      if (a[0] === b[0]) { output.splice(a[1], 0, null); return output; }
      const oriented = ([start, end]: Range, reversed: boolean): Label[] => (reversed ? numbers(start, end).reverse() : numbers(start, end));
      const joined = oriented(a, edit.index === a[0]);
      joined[joined.length - 1] = null;
      joined.push(...blanks(after.length - before.length + 1), ...oriented(b, edit.other !== b[0]).slice(1));
      return list.flatMap(([start, end]): Label[] => [...(start === Math.min(a[0], b[0]) ? joined : []), ...(start !== a[0] && start !== b[0] ? numbers(start, end) : [])]);
    }
    case "cut": {
      const split = edit.t < 1;
      const source = split ? editPath(before, { kind: "split", index: edit.index, t: edit.t }) : before;
      if (split) identity.splice(edit.index, 0, null);
      return cutLabels(source, identity, edit.index);
    }
    default: return output;
  }
}

/** 🧳️ Carries the radius list through a path edit; the answer is strictly ascending and in range of the edited path. */
export function remap(before: readonly Segment[], corners: readonly Corner[], edit: PathEdit): Corner[] {
  const after = editPath(before, edit), source = shapes(before), target = shapes(after);
  if (!source || !target) return [];
  const names = labels(before, after, edit), output = new Map<number, number>();
  for (const corner of corners) {
    const index = canonical(source, corner.index);
    if (index === null) continue;
    const position = names.indexOf(index);
    const found = position < 0 ? null : canonical(target, position);
    if (found !== null && !output.has(found)) output.set(found, corner.radius);
  }
  return [...output].sort((a, b) => a[0] - b[0]).map(([index, radius]) => ({ index, radius }));
}
