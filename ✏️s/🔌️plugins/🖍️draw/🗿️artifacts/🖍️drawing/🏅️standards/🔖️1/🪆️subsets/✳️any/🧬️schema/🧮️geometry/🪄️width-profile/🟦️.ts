/** 🪄️ Variable stroke width: stops, monotone interpolation, outline rings and stop edits; twin of the Rust module. */

type Point = [number, number];
/** 🎚️ The width at the arc-length fraction `at`: `left` and `right` of travel as factors of half the stroke width. */
export interface WidthStop { at: number; left: number; right: number }
/** 📍️ The place on a contour closest to the pointer; `side` is -1 left and 1 right of travel. */
export interface Location { at: number; distance: number; point: Point; side: number }
export interface ProfileStyle { width: number; cap: "butt" | "round" | "square"; join: "miter" | "round" | "bevel"; miterLimit: number; dash?: readonly number[]; dashOffset?: number }

export const MAXIMUM_WIDTH_STOPS = 64;
export const WIDTH_STOP_GAP = 1e-6;
const SAME = 1e-9;
const STRAIGHT = 1e-6;
const MAX_DEPTH = 8;
export const MAXIMUM_DASH_LENGTHS = 1024;
export const DASH_POINT_BUDGET = 65536;
/** 🧱️ The most flattened points of one contour a profile outlines. */
export const MAXIMUM_PROFILE_EDGES = 4096;
/** 🧱️ The most dashes of one contour a profile outlines. */
export const MAXIMUM_PROFILE_DASHES = 2048;
/** 🧱️ The most ring points one profiled contour may paint. */
export const MAXIMUM_PROFILE_POINTS = 65536;
const FINEST = 1 / 1024;
const ARC_STEPS = 1024;
const COARSER = [1, 8, 64];

/** ✅️ The error of an invalid stop list, or `null`: 1 to 64 stops, strictly ascending in 0..1, factors finite and not negative. */
export function validateWidthStops(stops: readonly WidthStop[]): string | null {
  if (!stops.length || stops.length > MAXIMUM_WIDTH_STOPS) return "drawing.document.width-profiles-hold-1-to-64-stops";
  if (!stops.every(stop => stop.at >= 0 && stop.at <= 1) || !stops.every((stop, k) => k === 0 || stops[k - 1]!.at < stop.at)) return "drawing.document.width-stops-ascend-within-0-and-1";
  if (!stops.every(stop => [stop.left, stop.right].every(factor => Number.isFinite(factor) && factor >= 0))) return "drawing.document.width-factors-must-be-finite-and-non-negative";
  return null;
}

function slope(points: readonly Point[], k: number): number {
  const sign = (x: number) => (x < 0 ? -1 : 1);
  const h0 = points[k]![0] - points[k - 1]![0], h1 = points[k + 1]![0] - points[k]![0];
  const s0 = (points[k]![1] - points[k - 1]![1]) / h0, s1 = (points[k + 1]![1] - points[k]![1]) / h1;
  const mean = (s0 * h1 + s1 * h0) / (h0 + h1);
  return (sign(s0) + sign(s1)) * Math.min(Math.abs(s0), Math.abs(s1), 0.5 * Math.abs(mean));
}

function tangentAt(points: readonly Point[], k: number): number {
  const last = points.length - 1;
  if (k > 0 && k < last) return slope(points, k);
  const [a, b] = k === 0 ? [0, 1] : [last - 1, last];
  const chord = (points[b]![1] - points[a]![1]) / (points[b]![0] - points[a]![0]);
  if (points.length === 2) return chord;
  return (3 * chord - slope(points, k === 0 ? 1 : last - 1)) / 2;
}

function interpolate(points: readonly Point[], at: number): number {
  const last = points.length - 1;
  if (at <= points[0]![0]) return points[0]![1];
  if (at >= points[last]![0]) return points[last]![1];
  let k = last - 1;
  while (k > 0 && points[k]![0] > at) k--;
  const h = points[k + 1]![0] - points[k]![0], u = (at - points[k]![0]) / h, v = 1 - u;
  const y0 = points[k]![1], y1 = points[k + 1]![1], a = y0 + h * tangentAt(points, k) / 3, b = y1 - h * tangentAt(points, k + 1) / 3;
  return v * v * v * y0 + 3 * v * v * u * a + 3 * v * u * u * b + u * u * u * y1;
}

/** 🌊️ The `[left, right]` factors at `at`; without a valid profile both are one. */
export function sampleWidth(stops: readonly WidthStop[], at: number): Point {
  if (validateWidthStops(stops) !== null || !Number.isFinite(at)) return [1, 1];
  const side = (pick: "left" | "right") => Math.max(0, interpolate(stops.map(stop => [stop.at, stop[pick]] as Point), at));
  return [side("left"), side("right")];
}

const span = (a: Point, b: Point) => Math.hypot(b[0] - a[0], b[1] - a[1]);
const finite = (p: Point) => Number.isFinite(p[0]) && Number.isFinite(p[1]);
interface Edge { from: Point; to: Point; direction: Point; start: number; length: number }

function edges(points: readonly Point[], closed: boolean): { list: Edge[]; total: number } {
  const clean: Point[] = [];
  for (const p of points) if (finite(p) && (!clean.length || span(clean.at(-1)!, p) > SAME)) clean.push(p);
  if (closed && clean.length > 1 && span(clean[0]!, clean.at(-1)!) > SAME) clean.push(clean[0]!);
  let total = 0;
  const list = clean.slice(1).map((to, k): Edge => {
    const from = clean[k]!, length = span(from, to), edge: Edge = { from, to, direction: [(to[0] - from[0]) / length, (to[1] - from[1]) / length], start: total, length };
    total += length;
    return edge;
  });
  return { list, total };
}

interface Span { s: Point; from: Point; to: Point; direction: Point; half: [Point, Point] }
type Sample = [number, Point];

function spans(edge: Edge, total: number, stops: readonly WidthStop[], half: number, tolerance: number): Span[] {
  const halves = (at: number): Point => { const [l, r] = sampleWidth(stops, at); return [l * half, r * half]; };
  const refine = (a: Sample, b: Sample, depth: number, out: Sample[]): void => {
    const flat = depth >= MAX_DEPTH || b[0] - a[0] <= FINEST || [0.25, 0.5, 0.75].every(share => {
      const inner = halves(a[0] + (b[0] - a[0]) * share);
      return [0, 1].every(side => Math.abs(inner[side]! - (a[1][side]! + (b[1][side]! - a[1][side]!) * share)) <= tolerance);
    });
    if (flat) { out.push(b); return; }
    const at = (a[0] + b[0]) / 2, middle: Sample = [at, halves(at)];
    refine(a, middle, depth + 1, out);
    refine(middle, b, depth + 1, out);
  };
  const valid = validateWidthStops(stops) === null;
  {
    const low = edge.start / total, high = (edge.start + edge.length) / total;
    const marks = [low, ...(valid ? stops.map(stop => stop.at).filter(at => at > low + SAME && at < high - SAME) : []), high];
    const samples: Sample[] = [[low, halves(low)]];
    for (let k = 1; k < marks.length; k++) refine([marks[k - 1]!, halves(marks[k - 1]!)], [marks[k]!, halves(marks[k]!)], 0, samples);
    const place = (at: number): Point => { const along = at * total - edge.start; return [edge.from[0] + edge.direction[0] * along, edge.from[1] + edge.direction[1] * along]; };
    const count = samples.length - 1;
    return samples.slice(1).map((next, k): Span => ({ s: [samples[k]![0] * total, next[0] * total], from: k === 0 ? edge.from : place(samples[k]![0]), to: k + 1 === count ? edge.to : place(next[0]), direction: edge.direction, half: [samples[k]![1], next[1]] }));
  }
}

/** A step count that is no number, from no sweep at no tolerance, takes the least. */
const arcSteps = (radius: number, sweep: number, tolerance: number) => {
  const wanted = Math.ceil(Math.abs(sweep) / (2 * Math.acos(Math.max(-1, 1 - tolerance / radius))));
  return Number.isNaN(wanted) ? 2 : Math.min(ARC_STEPS, Math.max(2, wanted));
};
const offset = (p: Point, d: Point, h: number): Point => [p[0] - d[1] * h, p[1] + d[0] * h];

function circular(center: Point, radius: number, start: number, sweep: number, tolerance: number, out: Point[]): void {
  const steps = arcSteps(radius, sweep, tolerance);
  for (let k = 0; k <= steps; k++) { const angle = start + sweep * k / steps; out.push([center[0] + radius * Math.cos(angle), center[1] + radius * Math.sin(angle)]); }
}

function join(previous: Span, next: Span, side: number, style: ProfileStyle, tolerance: number, out: Point[]): void {
  const index = side > 0 ? 1 : 0, p = next.from, into = previous.direction, away = next.direction;
  const h0 = previous.half[1][index]!, h1 = next.half[0][index]!, a = offset(p, into, side * h0), b = offset(p, away, side * h1);
  if (span(a, b) <= SAME) { out.push(a); return; }
  const cross = into[0] * away[1] - into[1] * away[0], dot = into[0] * away[0] + into[1] * away[1], reversal = dot < -1 + STRAIGHT;
  if (Math.abs(cross) < STRAIGHT && dot > 0) { out.push(a, b); return; }
  if (!reversal && cross * side > 0) { out.push(a, p, b); return; }
  const even = Math.abs(h0 - h1) <= SAME;
  if (even && style.join === "round") circular(p, h0, Math.atan2(a[1] - p[1], a[0] - p[0]), reversal ? -Math.PI * side : Math.atan2(cross, dot), tolerance, out);
  else if (even && style.join === "miter" && !reversal && Math.sqrt(2 / (1 + dot)) <= style.miterLimit) {
    const h = side * h0 / (1 + dot);
    out.push(a, [p[0] - (into[1] + away[1]) * h, p[1] + (into[0] + away[0]) * h], b);
  } else out.push(a, b);
}

function cap(p: Point, direction: Point, [left, right]: Point, forward: number, style: ProfileStyle, tolerance: number, out: Point[]): void {
  const radius = (left + right) / 2;
  if (radius <= SAME) return;
  if (style.cap === "square") {
    const q: Point = [p[0] + direction[0] * radius * forward, p[1] + direction[1] * radius * forward];
    const ends = [offset(q, direction, -left), offset(q, direction, right)];
    out.push(...(forward > 0 ? ends : ends.reverse()));
  } else if (style.cap === "round") {
    const center = offset(p, direction, (right - left) / 2);
    circular(center, radius, Math.atan2(-forward * direction[0], forward * direction[1]), Math.PI, tolerance, out);
  }
}

function dotOutline(p: Point, direction: Point, [left, right]: Point, style: ProfileStyle, tolerance: number): Point[][] {
  const radius = (left + right) / 2;
  if (radius <= SAME || style.cap === "butt") return [];
  const center = offset(p, direction, (right - left) / 2);
  if (style.cap === "square") {
    const along = (sign: number): Point => [center[0] + direction[0] * radius * sign, center[1] + direction[1] * radius * sign];
    return [[offset(along(-1), direction, -radius), offset(along(1), direction, -radius), offset(along(1), direction, radius), offset(along(-1), direction, radius)]];
  }
  const ring: Point[] = [];
  circular(center, radius, 0, 2 * Math.PI, tolerance, ring);
  ring.pop();
  return [ring];
}

function tidy(ring: readonly Point[]): Point[][] {
  const output: Point[] = [];
  for (const p of ring) if (!output.length || span(output.at(-1)!, p) > SAME) output.push(p);
  while (output.length > 1 && span(output[0]!, output.at(-1)!) <= SAME) output.pop();
  return output.length > 2 ? [output] : [];
}

interface Dash { from: number; to: number; wrap: number | null; direction: Point; painted: boolean }

/** 🚥️ The dashes of one contour as the plain stroke cuts them; `null` is solid. */
function dashing(list: readonly Edge[], total: number, closed: boolean, dash: readonly number[], dashOffset: number): Dash[] | null {
  if (dash.length > MAXIMUM_DASH_LENGTHS || !dash.every(value => Number.isFinite(value) && value >= 0) || !Number.isFinite(dashOffset)) throw new Error("drawing.stroke.invalid-dash");
  const pattern = dash.length % 2 ? [...dash, ...dash] : [...dash];
  const cycle = pattern.reduce((sum, value) => sum + value, 0);
  if (cycle === 0 || !pattern.some((value, k) => k % 2 === 1 && value > 0)) return null;
  let at = 0, skip = ((dashOffset % cycle) + cycle) % cycle;
  while (skip > 0 && skip >= pattern[at]!) { skip -= pattern[at]!; at = (at + 1) % pattern.length; }
  let remaining = pattern[at]! - skip, edge = 0, position = 0, points = 0;
  const runs: Dash[] = [];
  let active: Dash | null = null, first: Dash | null = null, last: Dash | null = null;
  for (;;) {
    const direction: Point = (list[edge] ?? list.at(-1))?.direction ?? [1, 0];
    if (remaining === 0) {
      if (at % 2 === 0 && !active) {
        const current = list[edge], here = current ? current.start + position : total;
        points += 2;
        active = { from: here, to: here, wrap: null, direction, painted: false };
        runs.push(active);
      }
      at = (at + 1) % pattern.length;
      remaining = pattern[at]!;
    } else {
      const current = list[edge];
      if (!current) break;
      const left = current.length - position, take = Math.min(left, remaining), endsEdge = take === left, endsDash = take === remaining;
      if (take > 0 && position + take === position) throw new Error("drawing.stroke.dash-budget");
      const from = current.start + position, to = endsEdge ? current.start + current.length : from + take;
      if (at % 2 === 0) {
        if (active) {
          active.to = to;
          if (active.painted) points += 1; else { active.painted = true; first ??= active; last = active; }
        } else {
          points += 2;
          active = { from, to, wrap: null, direction, painted: true };
          first ??= active;
          last = active;
          runs.push(active);
        }
      } else active = null;
      position += take;
      remaining -= take;
      if (endsDash) { at = (at + 1) % pattern.length; remaining = pattern[at]!; }
      if (endsEdge) { edge += 1; position = 0; }
    }
    if (points > DASH_POINT_BUDGET) throw new Error("drawing.stroke.dash-budget");
  }
  if (!list.length && at % 2 === 0 && !active) runs.push({ from: 0, to: 0, wrap: null, direction: [1, 0], painted: false });
  if (closed && first && last && first.from <= SAME && last.to >= total - SAME) {
    if (first === last) return null;
    first.wrap = last.from;
    runs.splice(runs.indexOf(last), 1);
  }
  return runs;
}

function slice(all: readonly Span[], from: number, to: number, halves: (s: number) => Point, out: Span[]): void {
  let low = 0, high = all.length;
  while (low < high) { const middle = (low + high) >> 1; if (all[middle]!.s[1] <= from + SAME) low = middle + 1; else high = middle; }
  for (let k = low; k < all.length && all[k]!.s[0] < to - SAME; k++) {
    const item = all[k]!, a = Math.max(from, item.s[0]), b = Math.min(to, item.s[1]);
    if (b - a <= SAME) continue;
    const place = (s: number): Point => [item.from[0] + item.direction[0] * (s - item.s[0]), item.from[1] + item.direction[1] * (s - item.s[0])];
    const cut: Span = { ...item, s: [item.s[0], item.s[1]], half: [item.half[0], item.half[1]] };
    if (a > item.s[0]) { cut.s[0] = a; cut.from = place(a); cut.half[0] = halves(a); }
    if (b < item.s[1]) { cut.s[1] = b; cut.to = place(b); cut.half[1] = halves(b); }
    out.push(cut);
  }
}



function fits(points: readonly Point[], closed: boolean, stops: readonly WidthStop[], style: ProfileStyle, tolerance: number): boolean {
  const vertices = points.length + (closed ? 1 : 0), dash = style.dash ?? [];
  if (vertices > MAXIMUM_PROFILE_EDGES + 1) return false;
  const factor = validateWidthStops(stops) === null ? Math.max(0, ...stops.flatMap(stop => [stop.left, stop.right])) : 1;
  const radius = Math.max(SAME, style.width / 2 * factor);
  const cycle = dash.reduce((sum, value) => sum + value, 0) * (1 + dash.length % 2);
  let length = 0, joins = 0;
  for (let k = 1; k < vertices; k++) {
    const a = points[k - 1]!, b = points[k % points.length]!, c = points[(k + 1) % points.length]!, step = span(a, b);
    if (Number.isFinite(step)) length += step;
    const sweep = k + 1 < vertices || closed ? Math.atan2((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]), (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1])) : 0;
    joins += style.join === "round" && Number.isFinite(sweep) ? arcSteps(radius, sweep, tolerance) + 4 : 6;
  }
  const dashes = cycle > 0 ? (length / cycle + 2) * Math.floor(dash.length * (1 + dash.length % 2) / 2) : 0;
  if (!(dashes <= MAXIMUM_PROFILE_DASHES)) return false;
  const caps = style.cap === "round" ? arcSteps(radius, Math.PI, tolerance) + 1 : 2;
  const spans = vertices + MAXIMUM_WIDTH_STOPS + 1 + 2 / FINEST + 2 * Math.ceil(dashes);
  return 4 * spans + joins + 2 * caps * (Math.ceil(dashes) + 1) <= MAXIMUM_PROFILE_POINTS;
}

/** 🪚️ Drops points closer than `tolerance` to the last kept one, so no dropped point is farther than that from the result. */
function thin(points: readonly Point[], tolerance: number): Point[] {
  const output: Point[] = [];
  for (const p of points) if (output.length <= MAXIMUM_PROFILE_EDGES + 1 && finite(p) && (!output.length || span(output.at(-1)!, p) > tolerance)) output.push(p);
  const last = points.at(-1);
  if (last && finite(last) && output.length && span(output.at(-1)!, last) > SAME) output.push(last);
  return output;
}

/** 🪜️ The contour and tolerance a profile is outlined with: as flattened, else coarser, else `null` for the plain stroke. */
export function profilePlan(points: readonly Point[], closed: boolean, stops: readonly WidthStop[], style: ProfileStyle, tolerance: number): { points: readonly Point[]; tolerance: number } | null {
  const slack = tolerance > 0 && Number.isFinite(tolerance) ? tolerance : 0.05;
  for (const factor of COARSER) {
    const candidate = factor === 1 ? points : thin(points, slack * factor);
    if (fits(candidate, closed, stops, style, slack * factor)) return { points: candidate, tolerance: slack * factor };
  }
  return null;
}

interface Range { first: number; count: number; from: number; to: number }
interface Ring { ranges: Range[]; loop: boolean; side: number; run: Dash | null }

/** ⏱️ The rings of one planned contour, one edge of one side per step. */
export class ProfileJob {
  private readonly points: readonly Point[];
  private readonly closed: boolean;
  private readonly stops: readonly WidthStop[];
  private readonly style: ProfileStyle;
  private readonly tolerance: number;
  private readonly list: Edge[];
  private readonly total: number;
  private readonly rings: Ring[] = [];
  private ring = 0;
  private stage = 0;
  private cursor = 0;
  private near: Span | null = null;
  private first: Span | null = null;
  private last: Span | null = null;
  private head: Point | null = null;
  private tail: Point | null = null;
  private held: Point[] = [];
  private early: Point[] = [];
  private count = 0;
  private output: Point[] = [];

  constructor(points: readonly Point[], closed: boolean, stops: readonly WidthStop[], style: ProfileStyle, tolerance: number) {
    this.points = points;
    this.closed = closed;
    this.stops = stops;
    this.style = style;
    this.tolerance = tolerance;
    const { list, total } = edges(points, closed);
    this.list = list;
    this.total = total;
    if (!(style.width > 0 && Number.isFinite(style.width)) || (!list.length && !(points[0] && finite(points[0])))) return;
    const runs = dashing(list, total, closed, style.dash ?? [], style.dashOffset ?? 0);
    if (!list.length) {
      if (runs === null || runs.length) this.rings.push({ ranges: [], loop: false, side: 0, run: { from: 0, to: 0, wrap: null, direction: [1, 0], painted: false } });
    } else if (runs === null) {
      const ranges = [this.range(0, total)];
      if (closed) this.rings.push({ ranges, loop: true, side: -1, run: null }, { ranges, loop: true, side: 1, run: null });
      else this.rings.push({ ranges, loop: false, side: 0, run: null });
    } else for (const run of runs) this.rings.push({ ranges: [...(run.wrap !== null ? [this.range(run.wrap, total)] : []), this.range(run.from, run.to)], loop: false, side: 0, run });
  }

  private range(from: number, to: number): Range {
    const search = (beyond: (edge: Edge) => boolean) => { let low = 0, high = this.list.length; while (low < high) { const middle = (low + high) >> 1; if (beyond(this.list[middle]!)) high = middle; else low = middle + 1; } return low; };
    const first = search(edge => edge.start + edge.length > from + SAME);
    return { first, count: Math.max(0, search(edge => edge.start >= to - SAME) - first), from, to };
  }

  private halves(s: number): Point {
    const [left, right] = sampleWidth(this.stops, this.total > 0 ? s / this.total : 0);
    return [left * this.style.width / 2, right * this.style.width / 2];
  }

  private spansAt(ranges: readonly Range[], k: number): Span[] {
    for (const range of ranges) {
      if (k >= range.count) { k -= range.count; continue; }
      const output: Span[] = [];
      slice(spans(this.list[range.first + k]!, this.total, this.stops, this.style.width / 2, this.tolerance), range.from, range.to, s => this.halves(s), output);
      return output;
    }
    return [];
  }

  private emit(point: Point): void {
    if (!this.head) { this.head = this.tail = point; this.early = [point]; this.count = 1; return; }
    if (span(this.tail!, point) <= SAME) return;
    this.tail = point;
    if (span(this.head, point) <= SAME) { this.held.push(point); return; }
    for (const p of this.held) this.release(p);
    this.held = [];
    this.release(point);
  }

  private release(point: Point): void {
    if (++this.count > 3) { this.output.push(point); return; }
    this.early.push(point);
    if (this.count === 3) this.output.push(...this.early);
  }

  private joined(previous: Span, next: Span, side: number): void {
    const out: Point[] = [];
    join(previous, next, side, this.style, this.tolerance, out);
    if (side > 0) out.reverse();
    for (const p of out) this.emit(p);
  }

  private closingSpan(): Span {
    const edge = this.list.at(-1)!;
    return { s: [0, 0], from: edge.from, to: edge.to, direction: edge.direction, half: [[0, 0], this.halves(this.total)] };
  }

  private side(ring: Ring, side: number): void {
    const count = ring.ranges.reduce((sum, range) => sum + range.count, 0), back = side > 0, index = back ? 1 : 0;
    if (this.cursor < count) {
      const all = this.spansAt(ring.ranges, back ? count - 1 - this.cursor : this.cursor);
      this.cursor++;
      if (!all.length) return;
      const edgeFirst = all[0]!, edgeLast = all.at(-1)!;
      if (!back) {
        if (this.near) this.joined(this.near, edgeFirst, side);
        else if (ring.loop) this.joined(this.closingSpan(), edgeFirst, side);
        else this.emit(offset(edgeFirst.from, edgeFirst.direction, side * edgeFirst.half[0][index]!));
        for (let k = 1; k < all.length; k++) this.joined(all[k - 1]!, all[k]!, side);
        this.first ??= edgeFirst;
        this.last = this.near = edgeLast;
      } else {
        if (this.near) this.joined(edgeLast, this.near, side);
        else if (!ring.loop) this.emit(offset(edgeLast.to, edgeLast.direction, side * edgeLast.half[1][index]!));
        for (let k = all.length - 1; k > 0; k--) this.joined(all[k - 1]!, all[k]!, side);
        this.near = edgeFirst;
      }
      return;
    }
    if (!back && !ring.loop && this.near) this.emit(offset(this.near.to, this.near.direction, side * this.near.half[1][index]!));
    if (back && this.near) {
      if (ring.loop) this.joined(this.closingSpan(), this.near, side);
      else this.emit(offset(this.near.from, this.near.direction, side * this.near.half[0][index]!));
    }
    this.near = null;
    this.cursor = 0;
    this.stage = ring.loop ? 4 : this.stage + 1;
  }

  private dot(run: Dash): void {
    const found = this.list.length ? positionOn(this.points, this.closed, run.from / this.total) : { point: this.points[0]!, direction: [1, 0] as Point };
    if (found) this.output.push(...(dotOutline(found.point, this.list.length ? run.direction : found.direction, this.halves(run.from), this.style, this.tolerance)[0] ?? []));
    this.count = this.output.length ? 3 : 0;
  }

  private capped(span: Span, at: Point, half: Point, forward: number): void {
    const out: Point[] = [];
    cap(at, span.direction, half, forward, this.style, this.tolerance, out);
    for (const p of out) this.emit(p);
  }

  /** ▶️ The next points; `ringEnd` closes the ring they belong to, if any points were given for it. */
  step(): { points: Point[]; ringEnd: boolean; done: boolean } {
    const ring = this.rings[this.ring];
    if (!ring) return { points: [], ringEnd: false, done: true };
    this.output = [];
    if (ring.loop) this.stage === 4 || this.side(ring, ring.side);
    else if (this.stage === 0) {
      this.side(ring, -1);
      if ((this.stage as number) === 1 && !this.first) { if (ring.run) this.dot(ring.run); this.stage = 4; }
    } else if (this.stage === 1) { this.capped(this.last!, this.last!.to, this.last!.half[1], 1); this.stage = 2; }
    else if (this.stage === 2) this.side(ring, 1);
    else if (this.stage === 3) { this.capped(this.first!, this.first!.from, this.first!.half[0], -1); this.stage = 4; }
    const points = this.output, ringEnd = this.stage === 4;
    if (ringEnd) {
      this.ring++;
      this.stage = this.cursor = this.count = 0;
      this.near = this.first = this.last = this.head = this.tail = null;
      this.held = [];
      this.early = [];
    }
    return { points, ringEnd, done: false };
  }
}

/** ⭕️ Nonzero rings of a flattened contour: one for an open contour or a dash, two opposed for a closed one. A contour
 * beyond the limits of [`profilePlan`] paints the plain stroke. */
export function profileOutline(points: readonly Point[], closed: boolean, stops: readonly WidthStop[], style: ProfileStyle, tolerance: number): Point[][] {
  const plan = profilePlan(points, closed, stops, style, tolerance);
  const job = new ProfileJob(plan?.points ?? points, closed, plan ? stops : [], style, plan?.tolerance ?? (tolerance > 0 && Number.isFinite(tolerance) ? tolerance : 0.05));
  const rings: Point[][] = [];
  let ring: Point[] = [];
  for (;;) {
    const next = job.step();
    if (next.done) return rings;
    for (const p of next.points) ring.push(p);
    if (next.ringEnd) { if (ring.length) rings.push(ring); ring = []; }
  }
}

/** 🧿️ The point and travel direction at the arc-length fraction `at`. */
export function positionOn(points: readonly Point[], closed: boolean, at: number): { point: Point; direction: Point } | null {
  const { list, total } = edges(points, closed);
  if (!Number.isFinite(at)) return null;
  const target = Math.min(1, Math.max(0, at)) * total;
  const edge = list.find(edge => edge.start + edge.length >= target - SAME) ?? list.at(-1);
  if (!edge) return null;
  const along = Math.min(edge.length, Math.max(0, target - edge.start));
  return { point: [edge.from[0] + edge.direction[0] * along, edge.from[1] + edge.direction[1] * along], direction: edge.direction };
}

/** 🎯️ The place of the contour under the pointer. */
export function locate(points: readonly Point[], closed: boolean, pointer: Point): Location | null {
  if (!finite(pointer)) return null;
  const { list, total } = edges(points, closed);
  let best: Location | null = null;
  for (const edge of list) {
    const along = Math.min(edge.length, Math.max(0, (pointer[0] - edge.from[0]) * edge.direction[0] + (pointer[1] - edge.from[1]) * edge.direction[1]));
    const point: Point = [edge.from[0] + edge.direction[0] * along, edge.from[1] + edge.direction[1] * along];
    const distance = span(point, pointer), cross = edge.direction[0] * (pointer[1] - point[1]) - edge.direction[1] * (pointer[0] - point[0]);
    if (!best || distance < best.distance) best = { at: (edge.start + along) / total, distance, point, side: cross < 0 ? -1 : 1 };
  }
  return best;
}

/** 🤲️ Per stop the handle points on the contour, on the left tip and on the right tip. */
export function widthHandles(points: readonly Point[], closed: boolean, width: number, stops: readonly WidthStop[]): [Point, Point, Point][] {
  return stops.flatMap(stop => {
    const found = positionOn(points, closed, stop.at);
    return found ? [[found.point, offset(found.point, found.direction, -stop.left * width / 2), offset(found.point, found.direction, stop.right * width / 2)] as [Point, Point, Point]] : [];
  });
}

/** 🔎️ The stop within `reach` of `at`. */
export function nearestStop(stops: readonly WidthStop[], at: number, reach: number): number | null {
  let best: number | null = null;
  stops.forEach((stop, k) => { if (Math.abs(stop.at - at) <= reach && (best === null || Math.abs(stop.at - at) < Math.abs(stops[best]!.at - at))) best = k; });
  return best;
}

/** ➕️ A stop with the width there; an existing position answers that stop, a full or invalid list answers `null`. */
export function addWidthStop(stops: readonly WidthStop[], at: number): { stops: WidthStop[]; index: number } | null {
  if (!Number.isFinite(at) || (stops.length && validateWidthStops(stops) !== null)) return null;
  const clamped = Math.min(1, Math.max(0, at)), found = nearestStop(stops, clamped, WIDTH_STOP_GAP);
  if (found !== null) return { stops: [...stops], index: found };
  if (stops.length >= MAXIMUM_WIDTH_STOPS) return null;
  const [left, right] = sampleWidth(stops, clamped), index = stops.filter(stop => stop.at < clamped).length;
  const output = [...stops];
  output.splice(index, 0, { at: clamped, left, right });
  return { stops: output, index };
}

/** ↔️ Slides a stop, stopping short of its neighbours. */
export function moveWidthStop(stops: readonly WidthStop[], index: number, at: number): WidthStop[] {
  const output = [...stops], stop = stops[index];
  if (!stop || !Number.isFinite(at)) return output;
  const low = index > 0 ? stops[index - 1]!.at + WIDTH_STOP_GAP : 0, next = stops[index + 1], high = next ? next.at - WIDTH_STOP_GAP : 1;
  if (low <= high) output[index] = { ...stop, at: Math.min(high, Math.max(low, at)) };
  return output;
}

/** 🎚️ Sets the factors of a stop; negative ones become zero, ones that are not numbers change nothing. */
export function resizeWidthStop(stops: readonly WidthStop[], index: number, left: number, right: number): WidthStop[] {
  return stops.map((stop, k) => k === index ? { at: stop.at, left: Number.isFinite(left) ? Math.max(0, left) : stop.left, right: Number.isFinite(right) ? Math.max(0, right) : stop.right } : stop);
}

/** ➖️ Removes a stop; an empty answer means no profile. */
export const removeWidthStop = (stops: readonly WidthStop[], index: number): WidthStop[] => stops.filter((_, k) => k !== index);
