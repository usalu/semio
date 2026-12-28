/** 🔪️ Splits a path along a drawn open polyline and keeps the original curves exact; twin of the Rust module. */
import type { PathGeometrySegment as Segment } from "../../🟦️.ts";
import { arcGeometry, arcPoint, splitCubic, type ArcGeometry, type Point } from "../🟦️.ts";
import { assemble, contours, type Contour } from "../🪡️contours/🟦️.ts";

export const KNIFE_TRAIL_CAPACITY = 1024;
export const KNIFE_EDGE_CAPACITY = 4096;
export const KNIFE_CROSSING_CAPACITY = 1024;
export const KNIFE_SEARCH_CAPACITY = 65_536;
export const KNIFE_PAIR_CAPACITY = 4_000_000;
export const KNIFE_WINDING_CAPACITY = 400_000_000;
const FEW_EDGES = 512;
/** ⏱️ The elementary tests one turn aims at; one unit of work may overshoot it by less than `KNIFE_UNIT_CEILING`. */
export const KNIFE_TURN = 20_000;
export const KNIFE_UNIT_CEILING = 16_000;
const SCAN = 4_096;
const SEARCH_COST = 64;
const SAMPLES = 64;
const FLAT_BUDGET = 32_768;

/** 🧾️ What a cut answers: the pieces (a filled piece lists its outer contour first, then its holes), `null` when nothing is cut, or `"resolve"` when the closed contours cross or overlap and must be united first. */
export type Cut = Segment[][] | "resolve" | null;

/** ✂️ At most `limit` of `points`, evenly picked by ordinal with both ends kept. */
export function bounded<P>(points: readonly P[], limit: number): P[] {
  const most = Math.max(2, limit);
  if (points.length <= most) return [...points];
  return Array.from({ length: most }, (_, at) => points[Math.floor((at * (points.length - 1) + Math.floor((most - 1) / 2)) / (most - 1))]!);
}
const TANGENT_STEP = 1e-4;
const TAU = Math.PI * 2;

type Drawn = Exclude<Segment, { kind: "move" } | { kind: "close" }>;
type Hit = { ring: number; edge: number; t: number; s: number; point: Point };
type Half = { from: number; to: number; edges: Edge[] };

const distance = (a: Point, b: Point): number => Math.hypot(a[0] - b[0], a[1] - b[1]);
const mix = (a: Point, b: Point, t: number): Point => [a[0] * (1 - t) + b[0] * t, a[1] * (1 - t) + b[1] * t];
const boxOf = (points: readonly Point[]): number[] => points.reduce((all, p) => [Math.min(all[0]!, p[0]), Math.min(all[1]!, p[1]), Math.max(all[2]!, p[0]), Math.max(all[3]!, p[1])], [Infinity, Infinity, -Infinity, -Infinity]);
const apart = (a: readonly number[], b: readonly number[], eps: number): boolean => a[2]! + eps < b[0]! || b[2]! + eps < a[0]! || a[3]! + eps < b[1]! || b[3]! + eps < a[1]!;
const cross = (o: Point, a: Point, b: Point): number => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
const tooLarge = (): Error => new Error("drawing.knife.capacity");
const cubicValue = (f: readonly number[], t: number): number => { const u = 1 - t; return u * u * u * f[0]! + 3 * u * u * t * f[1]! + 3 * u * t * t * f[2]! + t * t * t * f[3]!; };

function cubicRoots(f: readonly number[], eps: number): number[] {
  if (f.every((value) => Math.abs(value) <= eps)) return [];
  const a = -f[0]! + 3 * f[1]! - 3 * f[2]! + f[3]!, b = 2 * (f[0]! - 2 * f[1]! + f[2]!), c = f[1]! - f[0]!;
  let knots = [0, 1];
  if (Math.abs(a) < 1e-12) {
    if (Math.abs(b) >= 1e-12) knots.push(-c / b);
  } else if (b * b - 4 * a * c >= 0) {
    const root = Math.sqrt(b * b - 4 * a * c);
    knots.push((-b + root) / (2 * a), (-b - root) / (2 * a));
  }
  knots = knots.filter((t) => t >= 0 && t <= 1).sort((x, y) => x - y);
  const out = knots.filter((t) => Math.abs(cubicValue(f, t)) <= eps);
  for (let at = 0; at + 1 < knots.length; at += 1) {
    let low = knots[at]!, high = knots[at + 1]!;
    const first = cubicValue(f, low), last = cubicValue(f, high);
    if (Math.abs(first) <= eps || Math.abs(last) <= eps || first * last > 0) continue;
    for (let step = 0; step < 60; step += 1) {
      const middle = (low + high) / 2;
      if (cubicValue(f, middle) * first > 0) low = middle;
      else high = middle;
    }
    out.push((low + high) / 2);
  }
  return out;
}

class Edge {
  readonly from: Point;
  readonly segment: Drawn;

  constructor(from: Point, segment: Drawn) {
    this.from = from;
    this.segment = segment;
  }

  get to(): Point {
    return this.segment.to;
  }

  private controls(): Point[] | null {
    const from = this.from, segment = this.segment, to = segment.to;
    if (segment.kind === "line") return [from, mix(from, to, 1 / 3), mix(from, to, 2 / 3), to];
    if (segment.kind === "quad") return [from, mix(from, segment.ctrl, 2 / 3), mix(to, segment.ctrl, 2 / 3), to];
    return segment.kind === "cubic" ? [from, segment.ctrl1, segment.ctrl2, to] : null;
  }

  private arc(): ArcGeometry | null {
    const segment = this.segment;
    return segment.kind === "arc" ? arcGeometry(this.from, [Math.abs(segment.rx), Math.abs(segment.ry)], segment.rotation, segment.largeArc, segment.sweep, segment.to) : null;
  }

  point(t: number): Point {
    if (this.segment.kind === "line") return mix(this.from, this.to, t);
    if (this.segment.kind === "arc") {
      const arc = this.arc();
      return arc ? arcPoint(arc, t) : mix(this.from, this.to, t);
    }
    const points = this.controls()!;
    return [cubicValue(points.map((p) => p[0]), t), cubicValue(points.map((p) => p[1]), t)];
  }

  flat(samples: number): Point[] {
    const steps = this.segment.kind === "line" ? 1 : samples;
    return Array.from({ length: steps + 1 }, (_, step) => this.point(step / steps));
  }

  bounds(): number[] {
    const points = this.controls();
    if (points) return boxOf(points);
    const arc = this.arc();
    if (!arc) return boxOf([this.from, this.to]);
    const reach = Math.max(arc.radii[0], arc.radii[1]);
    return [arc.center[0] - reach, arc.center[1] - reach, arc.center[0] + reach, arc.center[1] + reach];
  }

  reversed(): Edge {
    const segment = this.segment, to = this.from;
    const back: Drawn = segment.kind === "quad" ? { ...segment, to } : segment.kind === "cubic" ? { kind: "cubic", ctrl1: segment.ctrl2, ctrl2: segment.ctrl1, to } : segment.kind === "arc" ? { ...segment, sweep: !segment.sweep, to } : { kind: "line", to };
    return new Edge(this.to, back);
  }

  slice(t0: number, t1: number, from: Point, to: Point): Edge {
    const segment = this.segment;
    if (t0 <= 0 && t1 >= 1) return new Edge(from, { ...segment, to });
    if (segment.kind === "quad") return new Edge(from, { kind: "quad", ctrl: mix(mix(this.from, segment.ctrl, t0), mix(segment.ctrl, segment.to, t0), t1), to });
    if (segment.kind === "cubic") {
      const points: [Point, Point, Point, Point] = [this.from, segment.ctrl1, segment.ctrl2, segment.to];
      const left = splitCubic(points, t1)?.[0] ?? points;
      const part = splitCubic(left, t1 > 0 ? t0 / t1 : 0)?.[1] ?? left;
      return new Edge(from, { kind: "cubic", ctrl1: part[1], ctrl2: part[2], to });
    }
    const arc = this.arc();
    if (segment.kind === "arc" && arc) return new Edge(from, { kind: "arc", rx: arc.radii[0], ry: arc.radii[1], rotation: segment.rotation, largeArc: Math.abs(arc.sweep * (t1 - t0)) > Math.PI, sweep: segment.sweep, to });
    return new Edge(from, { kind: "line", to });
  }

  private roots(origin: Point, normal: Point, eps: number): number[] {
    const side = (point: Point): number => normal[0] * (point[0] - origin[0]) + normal[1] * (point[1] - origin[1]);
    const points = this.controls();
    if (points) return cubicRoots(points.map(side), eps);
    const arc = this.arc();
    if (!arc) return cubicRoots([this.from, mix(this.from, this.to, 1 / 3), mix(this.from, this.to, 2 / 3), this.to].map(side), eps);
    const sin = Math.sin(arc.rotation), cos = Math.cos(arc.rotation);
    const a = arc.radii[0] * (normal[0] * cos + normal[1] * sin), b = arc.radii[1] * (normal[1] * cos - normal[0] * sin);
    const reach = Math.hypot(a, b), offset = side(arc.center);
    if (reach === 0 || Math.abs(offset) > reach + eps || arc.sweep === 0) return [];
    const base = Math.atan2(b, a), half = Math.acos(Math.min(1, Math.max(-1, -offset / reach))), turn = TAU / Math.abs(arc.sweep);
    return [base + half, base - half].flatMap((angle) => {
      const t = ((((angle - arc.start) * Math.sign(arc.sweep)) % TAU) + TAU) % TAU / Math.abs(arc.sweep);
      if (t <= 1 + 1e-7) return [Math.min(t, 1)];
      return t >= turn - 1e-7 ? [0] : [];
    });
  }

  /** 🎯️ `[t on this edge, u on the segment a..b]` for every crossing or touch. */
  hits(a: Point, b: Point, eps: number): [number, number][] {
    const delta: Point = [b[0] - a[0], b[1] - a[1]], length = Math.hypot(delta[0], delta[1]);
    if (length <= eps) return [];
    const slack = eps / length;
    return this.roots(a, [-delta[1] / length, delta[0] / length], eps).flatMap((t): [number, number][] => {
      const point = this.point(t), u = ((point[0] - a[0]) * delta[0] + (point[1] - a[1]) * delta[1]) / (length * length);
      return u >= -slack && u <= 1 + slack ? [[t, Math.min(1, Math.max(0, u))]] : [];
    });
  }

  snap(t: number, eps: number): number {
    const point = this.point(t);
    return distance(point, this.from) <= eps ? 0 : distance(point, this.to) <= eps ? 1 : t;
  }
}

function edgesOf(contour: Contour): Edge[] {
  let from = contour.start;
  const edges = contour.edges.map((segment) => {
    const edge = new Edge(from, segment as Drawn);
    from = edge.to;
    return edge;
  });
  if (contour.closed && (from[0] !== contour.start[0] || from[1] !== contour.start[1])) edges.push(new Edge(from, { kind: "line", to: contour.start }));
  return edges;
}

function outline(edges: readonly Edge[], samples: number): Point[] {
  return edges.flatMap((edge) => edge.flat(samples).slice(0, -1));
}

function segmentDistance(point: Point, a: Point, b: Point): number {
  const dx = b[0] - a[0], dy = b[1] - a[1], length = Math.hypot(dx, dy);
  if (length === 0) return distance(point, a);
  const t = Math.min(length, Math.max(0, ((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length));
  return Math.hypot(point[0] - a[0] - (t * dx) / length, point[1] - a[1] - (t * dy) / length);
}

/** 🔎️ One winding and nearness test of two points against flattened rings, taken `SCAN` sides at a time. */
class Scan {
  readonly points: [Point, Point];
  private ring = 0;
  private at = 0;
  readonly turns: [number, number] = [0, 0];
  near = false;

  constructor(points: [Point, Point]) {
    this.points = points;
  }

  step(rings: readonly (readonly Point[])[], eps: number): [number, boolean] {
    const ring = rings[this.ring];
    if (!ring) return [1, true];
    const end = Math.min(ring.length, this.at + SCAN);
    for (let at = this.at; at < end; at += 1) {
      const a = ring[at]!, b = ring[(at + 1) % ring.length]!;
      this.near ||= segmentDistance(this.points[0], a, b) <= eps;
      this.points.forEach((point, side) => {
        if (a[1] > point[1] === b[1] > point[1]) return;
        if (a[0] + ((b[0] - a[0]) * (point[1] - a[1])) / (b[1] - a[1]) > point[0]) this.turns[side]! += b[1] > a[1] ? 1 : -1;
      });
    }
    const cost = (end - this.at) * 2 + 1;
    this.at = end;
    if (end === ring.length) {
      this.ring += 1;
      this.at = 0;
    }
    return [cost, this.ring === rings.length];
  }

  filled(side: 0 | 1, evenOdd: boolean): boolean {
    return evenOdd ? this.turns[side] % 2 !== 0 : this.turns[side] !== 0;
  }
}

function node(nodes: Point[], point: Point, eps: number): number {
  const at = nodes.findIndex((other) => distance(other, point) <= eps * 10);
  if (at >= 0) return at;
  nodes.push(point);
  return nodes.length - 1;
}

function pathOf(edges: readonly Edge[]): Segment[] {
  const first = edges[0];
  if (!first) return [];
  const out: Segment[] = [{ kind: "move", to: first.from }, ...edges.map((edge) => edge.segment)];
  const last = out.at(-1)!;
  if (last.kind === "line" && last.to[0] === first.from[0] && last.to[1] === first.from[1]) out.pop();
  out.push({ kind: "close" });
  return out;
}

function cutOpen(edges: readonly Edge[], hits: readonly Hit[]): Segment[][] | null {
  const count = edges.length;
  const cuts = spaced(hits.map((hit) => hit.edge + hit.t).filter((at) => at > 0 && at < count).sort((a, b) => a - b), 1e-7);
  if (!cuts.length) return null;
  const bounds = [0, ...cuts, count];
  return bounds.slice(1).map((high, piece) => {
    const out: Segment[] = [];
    edges.forEach((edge, index) => {
      const t0 = Math.max(0, bounds[piece]! - index), t1 = Math.min(1, high - index);
      if (t1 - t0 <= 1e-9) return;
      const part = edge.slice(t0, t1, t0 <= 0 ? edge.from : edge.point(t0), t1 >= 1 ? edge.to : edge.point(t1));
      if (!out.length) out.push({ kind: "move", to: part.from });
      out.push(part.segment);
    });
    return out;
  });
}

const validSegment = (segment: Segment): boolean => (segment.kind !== "arc" || (segment.rx >= 0 && segment.ry >= 0)) && Object.values(segment).every((value) => (Array.isArray(value) ? value.every(Number.isFinite) : typeof value !== "number" || Number.isFinite(value)));
const spaced = (sorted: readonly number[], gap: number): number[] => sorted.reduce<number[]>((kept, value) => (kept.length && value - kept.at(-1)! < gap ? kept : [...kept, value]), []);

type Phase = "flatten" | "cross" | "selfCross" | "meet" | "probe" | "recross" | "nodes" | "chords" | "prune" | "split" | "walk" | "holes" | "strands" | "open" | "done";
const PHASES: readonly Phase[] = ["flatten", "cross", "selfCross", "meet", "probe", "recross", "nodes", "chords", "prune", "split", "walk", "holes", "strands", "open", "done"];

type Outer = { size: number; flat: Point[]; segments: Segment[] };
type Hole = { size: number; probe: Point; segments: Segment[] };

/** 🎯️ One edge against one trail segment at `cursor` `[ring, edge, segment]`; boxes reject first. */
function crossUnit(loops: readonly Edge[][], trail: readonly Point[], eps: number, cursor: number[], searches: { count: number }, hits: Hit[]): [number, boolean] {
  const [ring, index, segment] = cursor as [number, number, number];
  const edges = loops[ring];
  if (!edges) return [1, true];
  const edge = edges[index];
  if (!edge) {
    cursor.splice(0, 4, ring + 1, 0, 0, 0);
    return [1, false];
  }
  if (segment + 1 >= trail.length) {
    cursor.splice(0, 4, ring, index + 1, 0, 0);
    return [1, false];
  }
  cursor[2]! += 1;
  const a = trail[segment]!, b = trail[segment + 1]!, box = edge.bounds();
  if (apart(box, boxOf([a, b]), eps)) return [1, false];
  const slack = eps * distance(a, b);
  const corners: Point[] = [[box[0]!, box[1]!], [box[2]!, box[1]!], [box[2]!, box[3]!], [box[0]!, box[3]!]];
  const sides = corners.map((corner) => cross(a, b, corner));
  if (sides.every((side) => side > slack) || sides.every((side) => side < -slack)) return [2, false];
  searches.count += 1;
  if (searches.count > KNIFE_SEARCH_CAPACITY) throw tooLarge();
  for (const [raw, u] of edge.hits(a, b, eps)) {
    const t = edge.snap(raw, eps);
    hits.push({ ring, edge: index, t, s: segment + u, point: edge.point(t) });
  }
  if (hits.length > KNIFE_CROSSING_CAPACITY) throw tooLarge();
  return [SEARCH_COST, false];
}

/** 🔪️ A resumable cut: `advance` does about `KNIFE_TURN` elementary tests, `finish` hands out the answer. */
export class CutJob {
  private readonly evenOdd: boolean;
  private readonly trail: Point[];
  private readonly closed: Segment[];
  private readonly loops: Edge[][];
  private readonly parts: Segment[][];
  private readonly strands: Edge[][];
  private readonly samples: number;
  private readonly eps: number;
  private phase: Phase;
  private cursor = [0, 0, 0, 0];
  private readonly searches = { count: 0 };
  private tests = 0;
  private windingWork = 0;
  private spent = 0;
  private rings: Edge[][] = [];
  private hits: Hit[] = [];
  private readonly flats: Point[][] = [];
  private readonly boxes: number[][] = [];
  private readonly flat: Point[][] = [];
  private readonly boundary: Point[][] = [];
  private meet: number[][] = [];
  private stops: number[] = [];
  private probes: number[] = [];
  private sides: string | null = null;
  private scan: Scan | null = null;
  private events: { s: number; point: Point }[] = [];
  private readonly nodes: Point[] = [];
  private readonly hitNodes: number[] = [];
  private path: Point[] = [];
  private chords: Half[] = [];
  private bridges: boolean[] = [];
  private used = new Set<number>();
  private readonly halves: Half[] = [];
  private leaving: number[][] = [];
  private taken: boolean[] = [];
  private cycle: number[] = [];
  private cycleFlat: Point[] = [];
  private cycleArea = 0;
  private outers: Outer[] = [];
  private readonly holes: Hole[] = [];
  private best: number | null = null;
  private pieces: Segment[][] = [];
  private changed = false;
  private resolve = false;
  private handed = false;

  /** 🚀️ Admits the path and the trail, both in the same coordinates. */
  constructor(segments: readonly Segment[], trail: readonly Point[], evenOdd: boolean) {
    if (!segments.every(validSegment)) throw new Error("drawing.path.invalid-path-geometry");
    const drawn = contours(segments).filter((part) => part.edges.length);
    this.evenOdd = evenOdd;
    this.trail = trail.filter((point) => point.every(Number.isFinite)).filter((point, at, all) => at === 0 || point[0] !== all[at - 1]![0] || point[1] !== all[at - 1]![1]);
    const closed = drawn.filter((part) => part.closed), open = drawn.filter((part) => !part.closed);
    this.closed = assemble(closed);
    this.loops = closed.map(edgesOf);
    this.parts = open.map((part) => assemble([part]));
    this.strands = open.map(edgesOf);
    const short = this.trail.length < 2;
    if (!short && (this.trail.length > KNIFE_TRAIL_CAPACITY || [...this.loops, ...this.strands].reduce((sum, edges) => sum + edges.length, 0) > KNIFE_EDGE_CAPACITY)) throw tooLarge();
    const curves = this.loops.flat().filter((edge) => edge.segment.kind !== "line").length;
    this.samples = Math.min(SAMPLES, Math.max(8, Math.floor(FLAT_BUDGET / Math.max(1, curves))));
    const reach = [...[...this.loops, ...this.strands].flat().map((edge) => edge.bounds()), boxOf(this.trail)].flat().filter(Number.isFinite);
    this.eps = 1e-7 * reach.reduce((most, value) => Math.max(most, Math.abs(value)), 1);
    this.phase = short ? "done" : "flatten";
  }

  /** ▶️ Works until about `budget` elementary tests are spent; `true` once the answer is ready. */
  advance(budget: number): boolean {
    this.spent = 0;
    while (this.phase !== "done") {
      this.spent += this.unit();
      if (this.spent >= budget) break;
    }
    return this.phase === "done";
  }

  /** 🧾️ The elementary tests the last turn spent. */
  lastTurnCost(): number {
    return this.spent;
  }

  /** 📊️ Finished and total progress units; never goes backwards. */
  progress(): { done: number; total: number } {
    const lengths: Partial<Record<Phase, number>> = { cross: this.loops.length, meet: this.flats.length, probe: this.loops.length, recross: this.rings.length, chords: this.events.length, walk: this.halves.length };
    const of = lengths[this.phase], part = of === undefined ? 0 : Math.min(999, Math.floor((this.cursor[0]! * 1000) / Math.max(1, of)));
    return { done: PHASES.indexOf(this.phase) * 1000 + part, total: (PHASES.length - 1) * 1000 };
  }

  /** 🏁️ The answer, handed out once after `advance` returned `true`, else `undefined`. */
  finish(): Cut | undefined {
    if (this.phase !== "done" || this.handed) return undefined;
    this.handed = true;
    return this.resolve ? "resolve" : this.changed ? this.pieces : null;
  }

  private enter(phase: Phase): void {
    this.phase = phase;
    this.cursor = [0, 0, 0, 0];
    this.scan = null;
  }

  private giveUp(): void {
    this.resolve = true;
    this.enter("done");
  }

  private openStrands(): void {
    if (!this.changed && this.closed.length) this.pieces.push(this.closed);
    this.hits = [];
    this.enter("strands");
  }

  private unit(): number {
    const eps = this.eps;
    switch (this.phase) {
      case "flatten": {
        const [ring, index] = this.cursor as [number, number];
        const edges = this.loops[ring];
        if (!edges) {
          this.enter("cross");
          return 1;
        }
        const edge = edges[index];
        if (!edge) {
          this.cursor = [ring + 1, 0, 0, 0];
          return 1;
        }
        const points = edge.flat(this.samples);
        if (index === 0) this.flat.push([]);
        this.flat.at(-1)!.push(...points.slice(0, -1));
        this.boxes.push(boxOf(points));
        this.flats.push(points);
        this.cursor[1]! += 1;
        return points.length;
      }
      case "cross": {
        const [cost, done] = crossUnit(this.loops, this.trail, eps, this.cursor, this.searches, this.hits);
        if (done) {
          this.enter("selfCross");
          this.cursor = [0, 2, 0, 0];
        }
        return cost;
      }
      case "meet": return this.meetUnit();
      case "probe": return this.probeUnit();
      case "recross": {
        const [cost, done] = crossUnit(this.rings, this.trail, eps, this.cursor, this.searches, this.hits);
        if (done) {
          for (const hit of this.hits) this.events.push({ s: hit.s, point: hit.point });
          this.events.sort((a, b) => a.s - b.s);
          this.enter("nodes");
        }
        return cost;
      }
      case "selfCross": {
        const [first, second] = this.cursor as [number, number], trail = this.trail;
        if (first + 1 >= trail.length) {
          if (!this.loops.length || (!this.hits.length && !this.events.length)) this.openStrands();
          else {
            this.meet = this.flats.map(() => []);
            this.enter("meet");
            this.cursor = [0, 0, 0, 2];
          }
          return 1;
        }
        if (second + 1 >= trail.length) {
          this.cursor = [first + 1, first + 3, 0, 0];
          return 1;
        }
        this.cursor[1]! += 1;
        if (apart(boxOf([trail[first]!, trail[first + 1]!]), boxOf([trail[second]!, trail[second + 1]!]), eps)) return 1;
        const edge = new Edge(trail[first]!, { kind: "line", to: trail[first + 1]! });
        for (const [t, u] of edge.hits(trail[second]!, trail[second + 1]!, eps)) {
          const point = edge.point(t);
          this.events.push({ s: first + t, point }, { s: second + u, point });
        }
        if (this.events.length > KNIFE_CROSSING_CAPACITY * 2) throw tooLarge();
        return SEARCH_COST;
      }
      case "nodes": {
        const hit = this.hits[this.cursor[0]!];
        if (!hit) {
          this.enter("chords");
          return 1;
        }
        this.hitNodes.push(node(this.nodes, hit.point, eps));
        this.cursor[0]! += 1;
        return this.nodes.length;
      }
      case "chords": return this.chordUnit();
      case "prune": return this.pruneUnit();
      case "split": return this.splitUnit();
      case "walk": return this.walkUnit();
      case "holes": return this.holeUnit();
      case "strands": {
        const [cost, done] = crossUnit(this.strands, this.trail, eps, this.cursor, this.searches, this.hits);
        if (done) this.enter("open");
        return cost;
      }
      case "open": {
        const at = this.cursor[0]!, edges = this.strands[at];
        if (!edges) {
          this.enter("done");
          return 1;
        }
        const cost = edges.length + this.hits.length + 1;
        const cuts = cutOpen(edges, this.hits.filter((hit) => hit.ring === at));
        if (cuts) {
          this.changed = true;
          this.pieces.push(...cuts);
        } else this.pieces.push(this.parts[at]!);
        this.cursor[0]! += 1;
        return cost;
      }
      default: return 1;
    }
  }

  /** 🪢️ One segment pair of two flattened edges, `cursor` `[first, second, a, b]`. */
  private meetUnit(): number {
    const eps = this.eps, [first, second, a, b] = this.cursor as [number, number, number, number], count = this.flats.length;
    if (first === count) {
      this.enter("probe");
      return 1;
    }
    if (second === count) {
      this.cursor = [first + 1, first + 1, 0, 2];
      return 1;
    }
    if (a + 1 >= this.flats[first]!.length || (a === 0 && apart(this.boxes[first]!, this.boxes[second]!, eps))) {
      this.cursor = [first, second + 1, 0, first === second + 1 ? 2 : 0];
      return 1;
    }
    if (b + 1 >= this.flats[second]!.length) {
      this.cursor = [first, second, a + 1, first === second ? a + 3 : 0];
      return 1;
    }
    this.cursor[3]! += 1;
    this.tests += 1;
    if (this.tests > KNIFE_PAIR_CAPACITY) throw tooLarge();
    const p = this.flats[first]![a]!, q = this.flats[first]![a + 1]!, c = this.flats[second]![b]!, d = this.flats[second]![b + 1]!;
    if (apart(boxOf([p, q]), boxOf([c, d]), eps)) return 1;
    const length = distance(p, q), other = distance(c, d);
    if (length <= eps || other <= eps) return 1;
    const turn = (q[0] - p[0]) * (d[1] - c[1]) - (q[1] - p[1]) * (d[0] - c[0]);
    if (Math.abs(turn) > 1e-9 * length * other) {
      const u = cross(p, c, d) / turn, v = cross(c, q, p) / turn, slack = eps / length, reach = eps / other;
      const inside = (position: number, flat: readonly Point[], edge: number): boolean => position > edge && position < flat.length - 1 - edge;
      if (u >= -slack && u <= 1 + slack && v >= -reach && v <= 1 + reach) {
        if (inside(a + u, this.flats[first]!, slack) && inside(b + v, this.flats[second]!, reach)) this.giveUp();
        this.meet[first]!.push(a + Math.min(1, Math.max(0, u)));
        this.meet[second]!.push(b + Math.min(1, Math.max(0, v)));
      }
    } else if (Math.abs(cross(p, q, c)) <= eps * length) {
      const along = (point: Point): number => ((point[0] - p[0]) * (q[0] - p[0]) + (point[1] - p[1]) * (q[1] - p[1])) / (length * length);
      const low = Math.min(along(c), along(d)), high = Math.max(along(c), along(d));
      if ((Math.min(high, 1) - Math.max(low, 0)) * length > eps * 10) this.giveUp();
    }
    return 2;
  }

  /** 🧭️ Decides which contours bound the fill, `cursor` `[contour, edges loaded in it, probe, edges loaded in all]`; a contour is dropped only when both sides of all its stretches are filled. */
  private probeUnit(): number {
    const eps = this.eps, [contour, loaded, probe, edge] = this.cursor as [number, number, number, number];
    if (this.scan) {
      const [cost, done] = this.scan.step(this.flat, eps);
      this.windingWork += cost;
      if (this.windingWork > KNIFE_WINDING_CAPACITY) throw tooLarge();
      if (done) {
        const found = `${this.scan.filled(0, this.evenOdd)},${this.scan.filled(1, this.evenOdd)}`;
        this.scan = null;
        this.cursor[2]! += 1;
        if (this.sides !== null && this.sides !== found) this.giveUp();
        this.sides = found;
      }
      return cost;
    }
    const edges = this.loops[contour];
    if (!edges) {
      this.hits = [];
      this.enter("recross");
      return 1;
    }
    if (probe < this.probes.length) {
      const points = this.flats[edge - 1]!, at = this.probes[probe]!;
      const segment = Math.min(points.length - 2, Math.floor(at)), a = points[segment]!, b = points[segment + 1]!, length = distance(a, b);
      if (length <= eps || this.stops.some((stop) => Math.abs(stop - at) * length < eps * 300)) {
        this.cursor[2]! += 1;
        return this.stops.length + 1;
      }
      const middle = mix(a, b, at - segment), normal: Point = [((a[1] - b[1]) / length) * eps * 100, ((b[0] - a[0]) / length) * eps * 100];
      this.scan = new Scan([[middle[0] + normal[0], middle[1] + normal[1]], [middle[0] - normal[0], middle[1] - normal[1]]]);
      return this.stops.length + 1;
    }
    if (loaded < edges.length) {
      const count = this.flats[edge]!.length - 1;
      this.stops = spaced([...this.meet[edge]!, 0, count].sort((a, b) => a - b), 1e-6);
      const places = this.flats.length <= FEW_EDGES ? [0.25, 0.5, 0.75] : [0.5];
      this.probes = this.stops.length === 2 ? places.map((part) => part * count) : this.stops.slice(1).map((stop, at) => (this.stops[at]! + stop) / 2);
      this.cursor = [contour, loaded + 1, 0, edge + 1];
      return this.stops.length + 1;
    }
    const sides = this.sides;
    this.sides = null;
    if (sides === "true,false") this.rings.push(edges);
    else if (sides === "false,true") this.rings.push([...edges].reverse().map((each) => each.reversed()));
    if (sides === "true,false" || sides === "false,true") this.boundary.push(this.flat[contour]!);
    else if (sides === "false,false") this.giveUp();
    const cost = this.flat[contour]!.length + 1;
    if (!this.resolve) {
      this.probes = [];
      this.cursor = [contour + 1, 0, 0, edge];
    }
    return cost;
  }

  /** 🌉️ Drops the chords that are bridges, one chord per unit at `cursor[0]`: without it the graph of the boundaries and the other chords no longer joins its ends, so it separates nothing. */
  private pruneUnit(): number {
    const at = this.cursor[0]!, chord = this.chords[at];
    if (chord) {
      const parents = this.nodes.map((_, node) => node);
      const root = (node: number): number => {
        while (parents[node] !== node) {
          parents[node] = parents[parents[node]!]!;
          node = parents[node]!;
        }
        return node;
      };
      const join = (a: number, b: number): void => {
        parents[root(a)] = root(b);
      };
      const firsts = new Map<number, number>();
      this.hits.forEach((hit, index) => {
        const node = this.hitNodes[index]!, first = firsts.get(hit.ring);
        if (first === undefined) firsts.set(hit.ring, node);
        else join(first, node);
      });
      this.chords.forEach((other, index) => {
        if (index !== at) join(other.from, other.to);
      });
      this.bridges.push(root(chord.from) !== root(chord.to));
      this.cursor[0]! += 1;
      return this.hits.length + this.chords.length + this.nodes.length;
    }
    this.chords = this.chords.filter((_, index) => !this.bridges[index]);
    if (!this.chords.length) this.openStrands();
    else {
      this.changed = true;
      this.used = new Set(this.chords.flatMap((each) => [each.from, each.to]));
      this.enter("split");
    }
    return this.nodes.length + 1;
  }

  /** ✂️ One stretch of the trail between two events: is it a chord through the fill. */
  private chordUnit(): number {
    const eps = this.eps, [at, stage] = this.cursor as [number, number];
    if (at + 1 >= this.events.length) {
      this.enter("prune");
      return 1;
    }
    const start = this.events[at]!, end = this.events[at + 1]!;
    if (this.scan) {
      const scan = this.scan, [cost, done] = scan.step(stage === 0 ? this.boundary : this.flat, eps * 10);
      if (!done) return cost;
      this.scan = null;
      if (stage === 0 && !scan.near) {
        this.cursor[1] = 1;
        this.scan = new Scan(scan.points);
        return cost;
      }
      this.cursor = [at + 1, 0, 0, 0];
      if (stage === 0 || !scan.filled(0, this.evenOdd)) return cost;
      const from = node(this.nodes, start.point, eps), to = node(this.nodes, end.point, eps), path = this.path;
      path[0] = this.nodes[from]!;
      path[path.length - 1] = this.nodes[to]!;
      this.chords.push({ from, to, edges: path.slice(1).map((point, index) => new Edge(path[index]!, { kind: "line", to: point })) });
      return cost + this.nodes.length * 2;
    }
    const path: Point[] = [start.point];
    for (const vertex of this.trail.slice(Math.floor(start.s) + 1, Math.floor(end.s) + 1)) if (distance(vertex, path.at(-1)!) > eps && distance(vertex, end.point) > eps) path.push(vertex);
    path.push(end.point);
    if (path.length === 2 && distance(start.point, end.point) <= eps * 10) {
      this.cursor = [at + 1, 0, 0, 0];
      return path.length;
    }
    const probe = mix(path[0]!, path[1]!, 0.5);
    this.path = path;
    this.cursor[1] = 0;
    this.scan = new Scan([probe, probe]);
    return path.length;
  }

  /** 🔨️ Splits one boundary edge at the chord ends on it, `cursor` `[ring, edge]`; after the last one the chords join the graph. */
  private splitUnit(): number {
    const eps = this.eps, [ring, index] = this.cursor as [number, number];
    const edges = this.rings[ring];
    if (!edges) {
      const count = this.chords.length;
      for (const chord of this.chords) this.halves.push(chord, { from: chord.to, to: chord.from, edges: [...chord.edges].reverse().map((edge) => edge.reversed()) });
      this.leaving = this.nodes.map(() => []);
      this.halves.forEach((half, at) => this.leaving[half.from]!.push(at));
      this.taken = this.halves.map(() => false);
      this.enter("walk");
      return count + this.halves.length + this.nodes.length;
    }
    const edge = edges[index];
    if (!edge) {
      this.cursor = [ring + 1, 0, 0, 0];
      return 1;
    }
    const inner = this.hits.map((hit, at) => ({ hit, at: this.hitNodes[at]! })).filter((each) => each.hit.ring === ring && each.hit.edge === index && each.hit.t > 0 && each.hit.t < 1 && this.used.has(each.at)).map((each) => ({ t: each.hit.t, at: each.at })).sort((a, b) => a.t - b.t).filter((cut, at, all) => at === 0 || cut.at !== all[at - 1]!.at);
    const cuts = [{ t: 0, at: node(this.nodes, edge.from, eps) }, ...inner, { t: 1, at: node(this.nodes, edge.to, eps) }];
    for (let at = 0; at + 1 < cuts.length; at += 1) {
      const low = cuts[at]!, high = cuts[at + 1]!;
      if (low.at === high.at && high.t - low.t < 0.5) continue;
      this.halves.push({ from: low.at, to: high.at, edges: [edge.slice(low.t, high.t, this.nodes[low.at]!, this.nodes[high.at]!)] });
    }
    this.cursor[1]! += 1;
    return this.hits.length + this.nodes.length * 2;
  }

  /** 🚶️ One step along the face being traced, `cursor[0]` the next unvisited start. */
  private walkUnit(): number {
    const eps = this.eps, start = this.cursor[0]!, current = this.cycle.at(-1);
    if (current === undefined) {
      if (start === this.halves.length) this.enter("holes");
      else if (this.taken[start]) this.cursor[0]! += 1;
      else {
        this.taken[start] = true;
        this.cycle.push(start);
        return this.trace(start) + 1;
      }
      return 1;
    }
    const heading = (edge: Edge, t: number, origin: Point): number => { const point = edge.point(t); return Math.atan2(point[1] - origin[1], point[0] - origin[0]); };
    const half = this.halves[current]!;
    const back = heading(half.edges.at(-1)!, 1 - TANGENT_STEP, this.nodes[half.to]!);
    let next = -1, best = Infinity;
    for (const at of this.leaving[half.to]!) {
      if (this.taken[at] && at !== start) continue;
      const candidate = this.halves[at]!;
      let turn = (((back - heading(candidate.edges[0]!, TANGENT_STEP, this.nodes[candidate.from]!)) % TAU) + TAU) % TAU;
      if (turn < 1e-7 || turn > TAU - 1e-7) turn = TAU;
      if (turn < best) [next, best] = [at, turn];
    }
    const cost = this.leaving[half.to]!.length + 1;
    if (next >= 0 && next !== start) {
      this.taken[next] = true;
      this.cycle.push(next);
      return cost + this.trace(next);
    }
    let done = cost;
    if (next === start) {
      const edges = this.cycle.flatMap((at) => this.halves[at]!.edges), flat = this.cycleFlat, a = flat.at(-1), b = flat[0];
      const size = a && b ? (this.cycleArea + a[0] * b[1] - b[0] * a[1]) / 2 : 0;
      done += edges.length;
      if (size > eps) this.outers.push({ size, flat, segments: pathOf(edges) });
      else if (size < -eps) this.holes.push({ size: -size, probe: edges[0]!.point(0.5), segments: pathOf(edges) });
    }
    this.cycle = [];
    this.cycleFlat = [];
    this.cycleArea = 0;
    this.cursor[0]! += 1;
    return done;
  }

  /** ➕️ Appends one half edge to the traced outline and its running shoelace sum; returns the points added. */
  private trace(half: number): number {
    const flat = outline(this.halves[half]!.edges, this.samples);
    for (const point of flat) {
      const last = this.cycleFlat.at(-1);
      if (last) this.cycleArea += last[0] * point[1] - point[0] * last[1];
      this.cycleFlat.push(point);
    }
    return flat.length;
  }

  /** 🕳️ Gives each hole to the smallest face around it, `cursor` `[hole, face]`. */
  private holeUnit(): number {
    const [hole, face] = this.cursor as [number, number];
    if (hole === this.holes.length) {
      this.pieces = this.outers.map((outer) => outer.segments);
      this.outers = [];
      this.openStrands();
      return this.pieces.length + 1;
    }
    if (face === this.outers.length) {
      if (this.best !== null) this.outers[this.best]!.segments.push(...this.holes[hole]!.segments);
      this.best = null;
      this.cursor = [hole + 1, 0, 0, 0];
      return 1;
    }
    const around = this.outers[face]!, inside = this.holes[hole]!;
    if (around.size <= inside.size * (1 + 1e-9)) {
      this.cursor[1]! += 1;
      return 1;
    }
    this.scan ??= new Scan([inside.probe, inside.probe]);
    const [cost, done] = this.scan.step([around.flat], 0);
    if (done) {
      if (this.scan.turns[0] !== 0 && (this.best === null || around.size < this.outers[this.best]!.size)) this.best = face;
      this.scan = null;
      this.cursor[1]! += 1;
    }
    return cost;
  }
}

/** 🔪️ Cuts `segments` with `trail`, both in the same coordinates, running a `CutJob` to its end. */
export function cut(segments: readonly Segment[], trail: readonly Point[], evenOdd: boolean): Cut {
  const job = new CutJob(segments, trail, evenOdd);
  while (!job.advance(KNIFE_TURN));
  return job.finish()!;
}
