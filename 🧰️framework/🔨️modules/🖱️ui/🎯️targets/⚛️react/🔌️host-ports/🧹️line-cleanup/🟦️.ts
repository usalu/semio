/** 🧹️ Bounded cleanup of classified projected segments into deterministic polylines. */
import { Ints, Pairs, Radix } from "../🧺️flat-lists/🟦️.ts";

export type LineClass = "section" | "outline" | "visible" | "hidden";
export type Point2 = [number, number];

/** 🎛️ Sizes in projected pixels below which runs heal and isolated fragments vanish. */
export interface CleanupOptions {
  readonly healingLength: number;
  /** 🫧️ Diagonal of the bounding box below which connected lines are one dot that says nothing, however long they wind. */
  readonly minimumExtent: number;
  /** 👻️ Whether hidden lines are drawn; otherwise only those near enough to heal other lines are cleaned. */
  readonly hidden?: boolean;
}

/** 〰️ One cleaned chain; a closed chain does not repeat its first point. */
export interface CleanupPolyline {
  readonly class: LineClass;
  readonly source: number;
  readonly points: Point2[];
  readonly closed: boolean;
}

/** 👣️ Result of one bounded unit of cleanup work. */
export type CleanupStep = { readonly kind: "pending" } | { readonly kind: "polyline"; readonly polyline: CleanupPolyline } | { readonly kind: "complete" };

const SCALE = 1024;
const COORDINATE_LIMIT = 1_048_576;
const WELD = 2;
const WELD_SQUARED = 4;
const SIMPLIFY = 1.415;
const SMOOTH_COSINE = -0.8660254037844386;
const HIGH_DEGREE = 64;
const BUDGET = 2048;
const NONE = -1;
const CLASSES: readonly LineClass[] = ["section", "outline", "visible", "hidden"];
const HIDDEN = CLASSES.indexOf("hidden");
const PHASES = ["collect", "sortPoints", "weld", "touch", "cull", "gridCount", "gridPrefix", "gridFill", "split", "sortPieces", "unique", "union", "measure", "compact", "degree", "prefix", "fill", "pairCarriers", "heal", "pairChains", "chain", "sortChains", "emit", "done"] as const;

type Phase = (typeof PHASES)[number];

/** 〽️ One cleaned chain on the snap grid: x and y alternate. */
interface Chain {
  readonly points: number[];
  readonly closed: boolean;
}

interface Run {
  rank: number;
  length: number;
  start: number;
  count: number;
  previous: number;
  next: number;
  version: number;
}

class Csr {
  starts: Int32Array;
  items: Int32Array;
  private total = 0;

  constructor(keys: number, items: number) {
    this.starts = new Int32Array(keys + 1);
    this.items = new Int32Array(items);
  }

  count(key: number): void {
    this.starts[key]!++;
  }

  prefix(key: number): void {
    this.total += this.starts[key]!;
    this.starts[key] = this.total;
  }

  fill(key: number, item: number): void {
    this.items[--this.starts[key]!] = item;
  }
}

/** 🚶️ Follows partnered half-edges to the end of one chain after another, open ones first. */
class Walk {
  private scan = 0;
  private cycles = false;
  private cursor = NONE;
  private start = NONE;
  closed = false;
  readonly halves = new Ints();
  private readonly visited: Uint8Array;

  constructor(edges: number) {
    this.visited = new Uint8Array(edges);
  }

  step(partner: Int32Array): boolean | undefined {
    const { visited, halves } = this;
    for (let work = 0; work < BUDGET; work++) {
      if (this.cursor !== NONE) {
        const half = this.cursor;
        visited[half >> 1] = 1;
        halves.push(half);
        const next = partner[half ^ 1]!;
        this.cursor = next === NONE || visited[next >> 1] ? NONE : next;
        if (this.cursor === NONE) {
          this.closed = next === this.start;
          return true;
        }
        continue;
      }
      if (this.scan === partner.length) {
        if (this.cycles) return undefined;
        this.cycles = true;
        this.scan = 0;
        continue;
      }
      const half = this.scan++;
      if (!visited[half >> 1] && (this.cycles || partner[half] === NONE)) {
        this.cursor = this.start = half;
        halves.length = 0;
      }
    }
    return false;
  }
}

class Heap {
  private readonly keys: [number, number, number, number][] = [];

  push(length: number, rank: number, index: number, version: number): void {
    const keys = this.keys;
    keys.push([length, -rank, index, version]);
    for (let child = keys.length - 1; child > 0; ) {
      const parent = (child - 1) >> 1;
      if (compareKeys(keys[parent]!, keys[child]!) <= 0) break;
      [keys[parent], keys[child]] = [keys[child]!, keys[parent]!];
      child = parent;
    }
  }

  pop(): [number, number] | undefined {
    const keys = this.keys;
    const top = keys[0];
    if (!top) return undefined;
    const last = keys.pop()!;
    if (keys.length > 0) {
      keys[0] = last;
      for (let parent = 0; ; ) {
        let child = 2 * parent + 1;
        if (child >= keys.length) break;
        if (child + 1 < keys.length && compareKeys(keys[child + 1]!, keys[child]!) < 0) child++;
        if (compareKeys(keys[parent]!, keys[child]!) <= 0) break;
        [keys[parent], keys[child]] = [keys[child]!, keys[parent]!];
        parent = child;
      }
    }
    return [top[2], top[3]];
  }
}

function compareKeys(a: readonly number[], b: readonly number[]): number {
  for (let index = 0; index < a.length; index++) if (a[index] !== b[index]) return a[index]! - b[index]!;
  return 0;
}

function compareChains(a: readonly number[], b: readonly number[]): number {
  const length = Math.min(a.length, b.length);
  for (let at = 0; at < length; at++) if (a[at] !== b[at]) return a[at]! - b[at]!;
  return a.length - b.length;
}

function turn(x: number, y: number): number {
  const ratio = x / (Math.abs(x) + Math.abs(y));
  return y >= 0 ? 1 - ratio : 3 + ratio;
}

/** 📉️ Drops the points of an open polyline that stay within the snapping error of the line through their neighbours. */
function simplify(points: readonly number[]): number[] {
  const kept = [points[0]!, points[1]!];
  let anchorX = points[0]!, anchorY = points[1]!, open = true;
  let lowX = 0, lowY = 0, highX = 0, highY = 0, previousX = 0, previousY = 0;
  for (let at = 2; at < points.length; at += 2) {
    let x = points[at]! - anchorX, y = points[at + 1]! - anchorY;
    if (!open) {
      const inside = lowX * y - lowY * x >= 0 && x * highY - y * highX >= 0;
      if (!(inside && x * x + y * y > previousX * previousX + previousY * previousY && x * previousX + y * previousY > 0)) {
        anchorX = points[at - 2]!;
        anchorY = points[at - 1]!;
        kept.push(anchorX, anchorY);
        open = true;
        x = points[at]! - anchorX;
        y = points[at + 1]! - anchorY;
      }
    }
    const distance = x * x + y * y;
    if (distance > SIMPLIFY * SIMPLIFY) {
      const reach = Math.sqrt(distance - SIMPLIFY * SIMPLIFY);
      const nextLowX = x * reach + y * SIMPLIFY, nextLowY = y * reach - x * SIMPLIFY, nextHighX = x * reach - y * SIMPLIFY, nextHighY = y * reach + x * SIMPLIFY;
      if (open || lowX * nextLowY - lowY * nextLowX > 0) {
        lowX = nextLowX;
        lowY = nextLowY;
      }
      if (open || highX * nextHighY - highY * nextHighX < 0) {
        highX = nextHighX;
        highY = nextHighY;
      }
      open = false;
    }
    previousX = x;
    previousY = y;
  }
  kept.push(points[points.length - 2]!, points[points.length - 1]!);
  return kept;
}

/** 🔄️ The same loop from its lowest point on, in the direction that comes first. */
function canonicalLoop(points: readonly number[]): number[] {
  const count = points.length / 2;
  let low = 0;
  for (let index = 1; index < count; index++) if (points[2 * index]! < points[2 * low]! || (points[2 * index] === points[2 * low] && points[2 * index + 1]! < points[2 * low + 1]!)) low = index;
  let bestStart = NONE, bestStep = 1;
  for (let start = 0; start < count; start++) {
    if (points[2 * start] !== points[2 * low] || points[2 * start + 1] !== points[2 * low + 1]) continue;
    for (const step of [1, count - 1]) {
      let order = bestStart === NONE ? -1 : 0;
      for (let offset = 1; order === 0 && offset < count; offset++) {
        const a = 2 * ((start + offset * step) % count), b = 2 * ((bestStart + offset * bestStep) % count);
        order = points[a]! - points[b]! || points[a + 1]! - points[b + 1]!;
      }
      if (order < 0) {
        bestStart = start;
        bestStep = step;
      }
    }
  }
  const loop: number[] = [];
  for (let offset = 0; offset < count; offset++) {
    const at = 2 * ((bestStart + offset * bestStep) % count);
    loop.push(points[at]!, points[at + 1]!);
  }
  return loop;
}

/**
 * 🧼️ Turns classified segment soup into merged, healed and chained polylines in bounded steps.
 *
 * Endpoints snap to a 1/1024 px grid and endpoints at most two cells apart weld. A segment passes through
 * every welded vertex within two cells of its carrier line, so overlaps become identical edges.
 */
export class Cleanup {
  private readonly options: CleanupOptions;
  private phase: Phase = "collect";
  private cursor = 0;
  /** ✏️ Four coordinates, the class rank and the source of every segment. */
  private readonly points = new Ints(256);
  private readonly ranks = new Ints();
  private readonly sources = new Ints();
  private order = new Radix(0, []);
  private ends = new Int32Array(0);
  /** 🤏️ Vertices at which a line ends that is not hidden. */
  private touched = new Uint8Array(0);
  private readonly xs = new Ints();
  private readonly ys = new Ints();
  private readonly buckets = new Pairs();
  private readonly bucketHeads = new Ints();
  private readonly bucketLinks = new Ints();
  private last = NONE;
  private lowX = Infinity;
  private lowY = Infinity;
  private highX = -Infinity;
  private highY = -Infinity;
  private cell = 1;
  private columns = 1;
  private grid = new Csr(0, 0);
  /** 🧩️ Welded pieces, four entries each: lower vertex, higher vertex, rank, source. */
  private readonly pieces = new Ints(256);
  /** 🪡️ The distinct pieces in the same layout. */
  private edges = new Ints(256);
  private readonly hitKeys: number[] = [];
  private readonly hitVertices: number[] = [];
  private parents = new Int32Array(0);
  /** 📦️ Lowest and highest x and y of every vertex, then of everything connected to its root. */
  private boxes = new Int32Array(0);
  private adjacency = new Csr(0, 0);
  private partner = new Int32Array(0);
  private walk = new Walk(0);
  private chains: Chain[] = [];
  /** 🏷️ Rank, source and first point of every chain. */
  private readonly chainKeys = new Ints(256);

  constructor(options: CleanupOptions) { this.options = options; }

  /** 📥️ Adds one segment; rejects degenerate, non-finite or out-of-range input and input after the first step. */
  insert([p, q]: readonly [readonly [number, number], readonly [number, number]], lineClass: LineClass, source: number): boolean {
    return this.insertEnds(p[0], p[1], q[0], q[1], lineClass, source);
  }

  /** ✏️ Adds the segment between two points given by their coordinates. */
  insertEnds(px: number, py: number, qx: number, qy: number, lineClass: LineClass, source: number): boolean {
    if (this.phase !== "collect" || !(Math.abs(px) <= COORDINATE_LIMIT && Math.abs(py) <= COORDINATE_LIMIT && Math.abs(qx) <= COORDINATE_LIMIT && Math.abs(qy) <= COORDINATE_LIMIT)) return false;
    const ax = Math.floor(px * SCALE + 0.5), ay = Math.floor(py * SCALE + 0.5), bx = Math.floor(qx * SCALE + 0.5), by = Math.floor(qy * SCALE + 0.5);
    if (ax === bx && ay === by) return false;
    this.points.push(ax);
    this.points.push(ay);
    this.points.push(bx);
    this.points.push(by);
    this.ranks.push(CLASSES.indexOf(lineClass));
    this.sources.push(source);
    return true;
  }

  /** ⏳️ Completed fraction of the pipeline, monotone across steps. */
  progress(): number {
    return PHASES.indexOf(this.phase) / (PHASES.length - 1);
  }

  /** 👟️ Performs one bounded unit of work. */
  step(): CleanupStep {
    switch (this.phase) {
      case "collect": {
        const count = this.points.length / 2, data = this.points.data;
        this.ends = new Int32Array(count);
        this.order = new Radix(count, [{ data, stride: 2, offset: 0 }, { data, stride: 2, offset: 1 }]);
        this.advance();
        break;
      }
      case "sortPoints":
        if (this.order.step(2 * BUDGET)) this.advance();
        break;
      case "weld":
        this.weld();
        break;
      case "touch":
        this.each(this.options.hidden === false ? this.ranks.length : 0, (segment) => {
          if (this.ranks.data[segment] !== HIDDEN) this.touched[this.ends[2 * segment]!] = this.touched[this.ends[2 * segment + 1]!] = 1;
        });
        break;
      case "cull":
        this.each(this.options.hidden === false ? this.ranks.length : 0, (segment) => this.cull(segment));
        break;
      case "gridCount":
        this.each(this.xs.length, (vertex) => this.grid.count(this.key(vertex)));
        break;
      case "gridPrefix":
        this.each(this.grid.starts.length, (key) => this.grid.prefix(key));
        break;
      case "gridFill":
        this.each(this.xs.length, (vertex) => this.grid.fill(this.key(vertex), vertex));
        break;
      case "split":
        this.split();
        if (this.phaseIsNot("split")) {
          const { data, length } = this.pieces;
          this.order = new Radix(length / 4, [0, 1, 2, 3].map((offset) => ({ data, stride: 4, offset })));
        }
        break;
      case "sortPieces":
        if (this.order.step(2 * BUDGET)) this.advance();
        break;
      case "unique": {
        const { edges } = this, pieces = this.pieces.data, order = this.order.order;
        this.each(order.length, (index) => {
          const piece = 4 * order[index]!, last = edges.length - 4;
          if (last < 0 || edges.data[last] !== pieces[piece] || edges.data[last + 1] !== pieces[piece + 1]) for (let entry = 0; entry < 4; entry++) edges.push(pieces[piece + entry]!);
        });
        if (this.phaseIsNot("unique")) {
          this.parents = new Int32Array(this.xs.length);
          for (let vertex = 0; vertex < this.parents.length; vertex++) this.parents[vertex] = vertex;
          const xs = this.xs.data, ys = this.ys.data;
          this.boxes = new Int32Array(4 * this.xs.length);
          for (let vertex = 0; vertex < this.xs.length; vertex++) this.boxes.set([xs[vertex]!, ys[vertex]!, xs[vertex]!, ys[vertex]!], 4 * vertex);
        }
        break;
      }
      case "union":
        this.each(this.edges.length / 4, (edge) => {
          const a = this.root(this.edges.data[4 * edge]!), b = this.root(this.edges.data[4 * edge + 1]!);
          this.parents[Math.max(a, b)] = Math.min(a, b);
        });
        break;
      case "measure":
        this.each(this.xs.length, (vertex) => this.enclose(this.root(vertex), vertex));
        if (this.phaseIsNot("measure")) this.pieces.length = 0;
        break;
      case "compact": {
        const { edges, pieces } = this;
        this.each(edges.length / 4, (edge) => {
          if (this.extent(this.root(edges.data[4 * edge]!)) >= this.options.minimumExtent) for (let entry = 0; entry < 4; entry++) pieces.push(edges.data[4 * edge + entry]!);
        });
        if (this.phaseIsNot("compact")) {
          this.edges = pieces;
          this.adjacency = new Csr(this.xs.length, pieces.length / 2);
        }
        break;
      }
      case "degree":
        this.each(this.edges.length / 2, (half) => this.adjacency.count(this.vertex(half)));
        break;
      case "prefix":
        this.each(this.adjacency.starts.length, (key) => this.adjacency.prefix(key));
        break;
      case "fill":
        this.each(this.edges.length / 2, (index) => {
          const half = this.edges.length / 2 - 1 - index;
          this.adjacency.fill(this.vertex(half), half);
        });
        if (this.phaseIsNot("fill")) this.partner = new Int32Array(this.edges.length / 2).fill(NONE);
        break;
      case "pairCarriers":
        this.each(this.xs.length, (vertex) => this.pair(this.adjacency.items, this.adjacency.starts[vertex]!, this.adjacency.starts[vertex + 1]!, SMOOTH_COSINE));
        if (this.phaseIsNot("pairCarriers")) this.walk = new Walk(this.edges.length / 4);
        break;
      case "heal": {
        const walked = this.walk.step(this.partner);
        if (walked) this.heal();
        else if (walked === undefined) {
          this.partner.fill(NONE);
          this.advance();
        }
        break;
      }
      case "pairChains":
        this.each(this.xs.length, (vertex) => this.pairClasses(this.adjacency.starts[vertex]!, this.adjacency.starts[vertex + 1]!));
        if (this.phaseIsNot("pairChains")) this.walk = new Walk(this.edges.length / 4);
        break;
      case "chain": {
        const walked = this.walk.step(this.partner);
        if (walked) this.chain();
        else if (walked === undefined) {
          const { data } = this.chainKeys;
          this.order = new Radix(this.chains.length, [0, 1, 2, 3].map((offset) => ({ data, stride: 4, offset })));
          this.advance();
        }
        break;
      }
      case "sortChains":
        if (this.order.step(2 * BUDGET)) this.advance();
        break;
      case "emit":
        if (this.cursor < this.chains.length) return { kind: "polyline", polyline: this.emit() };
        this.advance();
        break;
      case "done":
        return { kind: "complete" };
    }
    return { kind: "pending" };
  }

  /** 🚪️ Releases retained storage in bounded steps; returns true once empty. Also cancels unfinished work. */
  closeStep(): boolean {
    this.phase = "done";
    if (this.chains.length > 0) {
      this.chains.length = Math.max(this.chains.length - BUDGET, 0);
      return false;
    }
    if (this.points.length > 0 || this.xs.length > 0) {
      for (const list of [this.points, this.ranks, this.sources, this.xs, this.ys, this.buckets, this.bucketHeads, this.bucketLinks]) list.release();
      this.ends = new Int32Array(0);
      this.grid = new Csr(0, 0);
      return false;
    }
    this.pieces.release();
    this.edges.release();
    this.chainKeys.release();
    this.parents = new Int32Array(0);
    this.boxes = new Int32Array(0);
    this.adjacency = new Csr(0, 0);
    this.partner = new Int32Array(0);
    this.walk = new Walk(0);
    this.order = new Radix(0, []);
    return true;
  }

  private advance(): void {
    this.cursor = 0;
    this.phase = PHASES[Math.min(PHASES.indexOf(this.phase) + 1, PHASES.length - 1)]!;
  }

  private phaseIsNot(phase: Phase): boolean {
    return this.phase !== phase;
  }

  private each(length: number, work: (index: number) => void): void {
    const end = Math.min(this.cursor + BUDGET, length);
    for (let index = this.cursor; index < end; index++) work(index);
    this.cursor = end;
    if (end === length) this.advance();
  }

  private weld(): void {
    const { points, xs, ys, ends, buckets, bucketHeads, bucketLinks } = this, order = this.order.order;
    this.each(ends.length, (index) => {
      const slot = order[index]!, x = points.data[2 * slot]!, y = points.data[2 * slot + 1]!, { last } = this;
      if (last !== NONE && points.data[2 * last] === x && points.data[2 * last + 1] === y) {
        ends[slot] = ends[last]!;
        return;
      }
      this.last = slot;
      let found = NONE;
      for (let column = (x - WELD) >> 2; column <= (x + WELD) >> 2; column++) {
        for (let row = (y - WELD) >> 2; row <= (y + WELD) >> 2; row++) {
          const bucket = buckets.find(column, row);
          for (let vertex = bucket === NONE ? NONE : bucketHeads.data[bucket]!; vertex !== NONE; vertex = bucketLinks.data[vertex]!) {
            const dx = xs.data[vertex]! - x, dy = ys.data[vertex]! - y;
            if ((found === NONE || vertex < found) && dx * dx + dy * dy <= WELD_SQUARED) found = vertex;
          }
        }
      }
      if (found === NONE) {
        found = xs.push(x);
        ys.push(y);
        const bucket = buckets.add(x >> 2, y >> 2);
        bucketLinks.push(bucket < 0 ? NONE : bucketHeads.data[bucket]!);
        if (bucket < 0) bucketHeads.push(found);
        else bucketHeads.data[bucket] = found;
        if (x < this.lowX) this.lowX = x;
        if (y < this.lowY) this.lowY = y;
        if (x > this.highX) this.highX = x;
        if (y > this.highY) this.highY = y;
      }
      ends[slot] = found;
    });
    if (this.phaseIsNot("weld")) {
      const count = Math.max(xs.length, 1);
      this.touched = new Uint8Array(xs.length);
      if (xs.length === 0) this.lowX = this.lowY = this.highX = this.highY = 0;
      const width = this.highX - this.lowX + 1, height = this.highY - this.lowY + 1;
      this.cell = Math.max(Math.ceil(Math.sqrt((width * height) / count)), 64);
      while ((Math.floor(width / this.cell) + 1) * (Math.floor(height / this.cell) + 1) > 4 * count + 1024) this.cell *= 2;
      this.columns = Math.floor(width / this.cell) + 1;
      this.grid = new Csr(this.columns * (Math.floor(height / this.cell) + 1), xs.length);
    }
  }

  /** ✂️ Collapses a hidden segment that neither meets another line nor is short enough to lie in a gap to heal. */
  private cull(segment: number): void {
    const { ends, touched } = this, xs = this.xs.data, ys = this.ys.data, first = ends[2 * segment]!, second = ends[2 * segment + 1]!;
    if (this.ranks.data[segment] !== HIDDEN || touched[first] || touched[second]) return;
    if (Math.hypot(xs[second]! - xs[first]!, ys[second]! - ys[first]!) >= this.options.healingLength * SCALE) ends[2 * segment + 1] = first;
  }

  private key(vertex: number): number {
    return Math.floor((this.ys.data[vertex]! - this.lowY) / this.cell) * this.columns + Math.floor((this.xs.data[vertex]! - this.lowX) / this.cell);
  }

  /** 🔪️ Cuts segments at every vertex they pass; `u` runs along the axis on which a segment is longer. */
  private split(): void {
    const { grid, cell, columns, ends, hitKeys, hitVertices } = this, count = this.ranks.length;
    const rows = (grid.starts.length - 1) / columns;
    let work = 0;
    while (work < BUDGET && this.cursor < count) {
      const segment = this.cursor++, first = ends[2 * segment]!, second = ends[2 * segment + 1]!;
      const rank = this.ranks.data[segment]!, source = this.sources.data[segment]!;
      work++;
      if (first === second) continue;
      const steep = Math.abs(this.ys.data[second]! - this.ys.data[first]!) > Math.abs(this.xs.data[second]! - this.xs.data[first]!);
      const us = steep ? this.ys.data : this.xs.data, vs = steep ? this.xs.data : this.ys.data;
      const lowU = steep ? this.lowY : this.lowX, lowV = steep ? this.lowX : this.lowY, lastU = (steep ? rows : columns) - 1, lastV = (steep ? columns : rows) - 1;
      const originU = us[first]!, originV = vs[first]!, directionU = us[second]! - originU, directionV = vs[second]! - originV;
      const square = directionU * directionU + directionV * directionV, limit = WELD_SQUARED * square, slope = directionV / directionU;
      const from = directionU >= 0 ? first : second, fromU = us[from]!, fromV = vs[from]!, toU = us[directionU >= 0 ? second : first]!;
      const cellU = (value: number) => Math.min(Math.max(Math.floor((value - lowU) / cell), 0), lastU), cellV = (value: number) => Math.min(Math.max(Math.floor((value - lowV) / cell), 0), lastV);
      let hits = 0;
      for (let line = cellU(fromU - WELD), stop = cellU(toU + WELD); line <= stop; line++) {
        const start = fromV + slope * (Math.max(lowU + line * cell - WELD, fromU) - fromU), end = fromV + slope * (Math.min(lowU + (line + 1) * cell + WELD, toU) - fromU);
        const last = cellV(Math.ceil(Math.max(start, end)) + 2 * WELD);
        for (let across = cellV(Math.floor(Math.min(start, end)) - 2 * WELD); across <= last; across++) {
          const key = steep ? line * columns + across : across * columns + line;
          for (let item = grid.starts[key]!, until = grid.starts[key + 1]!; item < until; item++) {
            const vertex = grid.items[item]!;
            work++;
            if (vertex === first || vertex === second) continue;
            const offsetU = us[vertex]! - originU, offsetV = vs[vertex]! - originV;
            const along = offsetU * directionU + offsetV * directionV;
            if (along <= 0 || along >= square) continue;
            const distance = directionU * offsetV - directionV * offsetU;
            if (distance * distance > limit) continue;
            let place = hits++;
            for (; place > 0 && (hitKeys[place - 1]! > along || (hitKeys[place - 1] === along && hitVertices[place - 1]! > vertex)); place--) {
              hitKeys[place] = hitKeys[place - 1]!;
              hitVertices[place] = hitVertices[place - 1]!;
              work++;
            }
            hitKeys[place] = along;
            hitVertices[place] = vertex;
          }
          work++;
        }
      }
      let previous = first;
      for (let index = 0; index <= hits; index++) {
        const next = index < hits ? hitVertices[index]! : second;
        this.pieces.push(Math.min(previous, next));
        this.pieces.push(Math.max(previous, next));
        this.pieces.push(rank);
        this.pieces.push(source);
        previous = next;
      }
    }
    if (this.cursor === count) this.advance();
  }

  private root(vertex: number): number {
    const parents = this.parents;
    while (parents[vertex] !== vertex) vertex = parents[vertex] = parents[parents[vertex]!]!;
    return vertex;
  }

  private enclose(root: number, vertex: number): void {
    const boxes = this.boxes, into = 4 * root, from = 4 * vertex;
    boxes[into] = Math.min(boxes[into]!, boxes[from]!);
    boxes[into + 1] = Math.min(boxes[into + 1]!, boxes[from + 1]!);
    boxes[into + 2] = Math.max(boxes[into + 2]!, boxes[from + 2]!);
    boxes[into + 3] = Math.max(boxes[into + 3]!, boxes[from + 3]!);
  }

  private extent(root: number): number {
    const boxes = this.boxes, at = 4 * root;
    return Math.hypot(boxes[at + 2]! - boxes[at]!, boxes[at + 3]! - boxes[at + 1]!) / SCALE;
  }

  private length(edge: number): number {
    const a = this.edges.data[4 * edge]!, b = this.edges.data[4 * edge + 1]!;
    const dx = this.xs.data[b]! - this.xs.data[a]!, dy = this.ys.data[b]! - this.ys.data[a]!;
    return Math.sqrt(dx * dx + dy * dy) / SCALE;
  }

  private vertex(half: number): number {
    return this.edges.data[4 * (half >> 1) + (half & 1)]!;
  }

  /** ➡️ The direction of a half-edge away from its own vertex along one axis. */
  private away(half: number, axis: Int32Array): number {
    return axis[this.vertex(half ^ 1)]! - axis[this.vertex(half)]!;
  }

  private cosine(a: number, b: number): number {
    const xs = this.xs.data, ys = this.ys.data;
    const ux = this.away(a, xs), uy = this.away(a, ys), vx = this.away(b, xs), vy = this.away(b, ys);
    return (ux * vx + uy * vy) / Math.sqrt((ux * ux + uy * uy) * (vx * vx + vy * vy));
  }

  /** 💞️ Joins the free half-edges `halves[from..to]` of one vertex in pairs, the straightest first. */
  private pair(halves: ArrayLike<number>, from: number, to: number, limit: number): void {
    const count = to - from, { partner } = this;
    if (count < 2) return;
    if (count === 2) {
      const a = halves[from]!, b = halves[from + 1]!;
      if (partner[a] === NONE && partner[b] === NONE && this.cosine(a, b) <= limit) {
        partner[a] = b;
        partner[b] = a;
      }
      return;
    }
    const candidates: [number, number, number][] = [];
    if (count <= HIGH_DEGREE) {
      for (let i = 0; i < count; i++) {
        for (let j = i + 1; j < count; j++) {
          const value = this.cosine(halves[from + i]!, halves[from + j]!);
          if (value <= limit) candidates.push([value, i, j]);
        }
      }
    } else {
      const turns = Array.from({ length: count }, (_, index) => turn(this.away(halves[from + index]!, this.xs.data), this.away(halves[from + index]!, this.ys.data)));
      const around = turns.map((_, index) => index).sort((i, j) => turns[i]! - turns[j]! || i - j);
      const half = Math.floor(count / 2);
      for (let index = 0; index < half; index++) {
        const i = Math.min(around[index]!, around[index + half]!), j = Math.max(around[index]!, around[index + half]!);
        candidates.push([this.cosine(halves[from + i]!, halves[from + j]!), i, j]);
      }
    }
    if (candidates.length > 1) candidates.sort(compareKeys);
    for (const [value, i, j] of candidates) {
      const a = halves[from + i]!, b = halves[from + j]!;
      if (value <= limit && partner[a] === NONE && partner[b] === NONE) {
        partner[a] = b;
        partner[b] = a;
      }
    }
  }

  /** 🎨️ Pairs the half-edges of one vertex among those of equal class and source. */
  private pairClasses(from: number, to: number): void {
    const { items } = this.adjacency, edges = this.edges.data;
    if (to - from < 2) return;
    const compare = (a: number, b: number) => edges[4 * (a >> 1) + 2]! - edges[4 * (b >> 1) + 2]! || edges[4 * (a >> 1) + 3]! - edges[4 * (b >> 1) + 3]!;
    let equal = true;
    for (let at = from + 1; equal && at < to; at++) equal = compare(items[from]!, items[at]!) === 0;
    if (equal) return this.pair(items, from, to, Infinity);
    if (to - from === 2) return;
    const halves = Array.from(items.subarray(from, to)).sort(compare);
    for (let start = 0, end = 1; end <= halves.length; end++) {
      if (end < halves.length && compare(halves[start]!, halves[end]!) === 0) continue;
      this.pair(halves, start, end, Infinity);
      start = end;
    }
  }

  private heal(): void {
    const { closed } = this.walk, halves = this.walk.halves.data, count = this.walk.halves.length, edges = this.edges.data;
    const rankOf = (index: number) => edges[4 * (halves[index]! >> 1) + 2]!;
    let mixed = false;
    for (let index = 1; !mixed && index < count; index++) mixed = rankOf(index) !== rankOf(0);
    if (!mixed) return;
    const runs: Run[] = [];
    for (let index = 0; index < count; index++) {
      const rank = rankOf(index), length = this.length(halves[index]! >> 1);
      const run = runs[runs.length - 1];
      if (run && run.rank === rank) {
        run.count++;
        run.length += length;
      } else runs.push({ rank, length, start: index, count: 1, previous: NONE, next: NONE, version: 0 });
    }
    if (closed && runs.length > 1 && runs[0]!.rank === runs[runs.length - 1]!.rank) {
      const tail = runs.pop()!;
      runs[0]!.start = tail.start;
      runs[0]!.count += tail.count;
      runs[0]!.length += tail.length;
    }
    const total = runs.length;
    if (total < 2) return;
    const healing = this.options.healingLength;
    const queue = new Heap();
    runs.forEach((run, index) => {
      run.previous = index > 0 ? index - 1 : closed ? total - 1 : NONE;
      run.next = index + 1 < total ? index + 1 : closed ? 0 : NONE;
      if (run.length < healing) queue.push(run.length, run.rank, index, 0);
    });
    for (let entry = queue.pop(); entry; entry = queue.pop()) {
      const [index, version] = entry;
      const run = runs[index]!;
      if (run.version !== version || run.previous === NONE || run.next === NONE) continue;
      const before = run.previous, after = run.next;
      const left = runs[before]!, tail = runs[after]!;
      if (tail.rank !== left.rank || left.rank === run.rank) continue;
      for (let offset = 0; offset < run.count; offset++) edges[4 * (halves[(run.start + offset) % count]! >> 1) + 2] = left.rank;
      run.version = NONE;
      left.count += run.count;
      left.length += run.length;
      if (after === before) {
        left.previous = left.next = NONE;
      } else {
        tail.version = NONE;
        left.count += tail.count;
        left.length += tail.length;
        left.next = tail.next === before ? NONE : tail.next;
        if (tail.next === before) left.previous = NONE;
        else if (tail.next !== NONE) runs[tail.next]!.previous = before;
      }
      left.version++;
      if (left.length < healing) queue.push(left.length, left.rank, before, left.version);
    }
  }

  private chain(): void {
    const { closed } = this.walk, halves = this.walk.halves.data, count = this.walk.halves.length;
    const xs = this.xs.data, ys = this.ys.data, edge = 4 * (halves[0]! >> 1);
    let points: number[] = [];
    if (closed) {
      const at = (index: number) => this.vertex(halves[index]!);
      const before = (a: number, b: number) => xs[a]! - xs[b]! || ys[a]! - ys[b]!;
      let low = at(0), anchor = 0;
      for (let index = 1; index < count; index++) if (before(at(index), low) < 0) low = at(index);
      const distance = (vertex: number) => (xs[vertex]! - xs[low]!) ** 2 + (ys[vertex]! - ys[low]!) ** 2;
      for (let index = 1; index < count; index++) {
        const order = distance(at(index)) - distance(at(anchor));
        if (order > 0 || (order === 0 && before(at(index), at(anchor)) < 0)) anchor = index;
      }
      for (let index = 0; index <= count; index++) {
        const vertex = at((anchor + index) % count);
        points.push(xs[vertex]!, ys[vertex]!);
      }
      points = simplify(points);
      points.length -= 2;
      points = canonicalLoop(points);
    } else {
      for (let index = 0; index < count; index++) {
        const vertex = this.vertex(halves[index]!);
        points.push(xs[vertex]!, ys[vertex]!);
      }
      const end = this.vertex(halves[count - 1]! ^ 1);
      points.push(xs[end]!, ys[end]!);
      if (count > 1) points = simplify(points);
      let order = 0;
      for (let from = 0, to = points.length - 2; order === 0 && from < points.length; from += 2, to -= 2) order = points[to]! - points[from]! || points[to + 1]! - points[from + 1]!;
      if (order < 0) {
        const reversed: number[] = [];
        for (let from = points.length - 2; from >= 0; from -= 2) reversed.push(points[from]!, points[from + 1]!);
        points = reversed;
      }
    }
    this.chainKeys.push(this.edges.data[edge + 2]!);
    this.chainKeys.push(this.edges.data[edge + 3]!);
    this.chainKeys.push(points[0]!);
    this.chainKeys.push(points[1]!);
    this.chains.push({ points, closed });
  }

  /** 📤️ Hands out the next chain; chains with one class, source and first point are ordered by their further points. */
  private emit(): CleanupPolyline {
    const { chains } = this, order = this.order.order, keys = this.chainKeys.data, at = this.cursor++;
    const same = (a: number, b: number) => keys[4 * a] === keys[4 * b] && keys[4 * a + 1] === keys[4 * b + 1] && keys[4 * a + 2] === keys[4 * b + 2] && keys[4 * a + 3] === keys[4 * b + 3];
    if (at + 1 < order.length && (at === 0 || !same(order[at - 1]!, order[at]!)) && same(order[at]!, order[at + 1]!)) {
      let end = at + 2;
      while (end < order.length && same(order[at]!, order[end]!)) end++;
      order.subarray(at, end).sort((a, b) => compareChains(chains[a]!.points, chains[b]!.points) || Number(chains[a]!.closed) - Number(chains[b]!.closed));
    }
    const index = order[at]!, { points, closed } = chains[index]!;
    const shared: Point2[] = new Array(points.length / 2);
    for (let point = 0; point < shared.length; point++) shared[point] = [points[2 * point]! / SCALE, points[2 * point + 1]! / SCALE];
    return { class: CLASSES[keys[4 * index]!]!, source: keys[4 * index + 1]!, points: shared, closed };
  }
}
