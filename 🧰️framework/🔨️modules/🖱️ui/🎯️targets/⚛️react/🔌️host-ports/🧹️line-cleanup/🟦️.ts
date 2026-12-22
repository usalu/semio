/** 🧹️ Bounded cleanup of classified projected segments into deterministic polylines. */

export type LineClass = "outline" | "visible" | "hidden";
export type Point2 = [number, number];

/** 🎛️ Lengths in projected pixels below which runs heal and isolated fragments vanish. */
export interface CleanupOptions {
  readonly healingLength: number;
  readonly minimumLength: number;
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
const CLASSES: readonly LineClass[] = ["outline", "visible", "hidden"];
const PHASES = ["collect", "sortPoints", "weld", "gridCount", "gridPrefix", "gridFill", "split", "sortPieces", "unique", "union", "measure", "compact", "degree", "prefix", "fill", "pairCarriers", "heal", "pairChains", "chain", "sortChains", "emit", "done"] as const;

type Phase = (typeof PHASES)[number];
type Compare<T> = (a: T, b: T) => number;

interface Entry {
  readonly x: number;
  readonly y: number;
  readonly slot: number;
}

interface Edge {
  readonly a: number;
  readonly b: number;
  rank: number;
  readonly source: number;
}

interface Chain {
  readonly rank: number;
  readonly source: number;
  readonly points: Point2[];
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

class Sorter<T> {
  private spare: T[] = [];
  private width = 0;
  private chunk = 0;
  private left = 0;
  private right = 0;
  private low = 0;

  step(data: T[], compare: Compare<T>): { done: boolean; data: T[] } {
    const length = data.length;
    if (this.chunk < length) {
      const end = Math.min(this.chunk + BUDGET, length);
      const sorted = data.slice(this.chunk, end).sort(compare);
      for (let index = 0; index < sorted.length; index++) data[this.chunk + index] = sorted[index]!;
      this.chunk = end;
      this.width = BUDGET;
      return { done: false, data };
    }
    if (this.width === 0 || this.width >= length) {
      this.spare = [];
      this.width = this.chunk = this.low = 0;
      return { done: true, data };
    }
    for (let work = 0; work < BUDGET * 2; work++) {
      const middle = Math.min(this.low + this.width, length);
      const high = Math.min(this.low + 2 * this.width, length);
      if (this.spare.length === this.low) {
        this.left = this.low;
        this.right = middle;
      }
      const takeLeft = this.left < middle && (this.right >= high || compare(data[this.left]!, data[this.right]!) <= 0);
      this.spare.push(data[takeLeft ? this.left++ : this.right++]!);
      if (this.spare.length === high) {
        this.low = high;
        if (high === length) {
          const merged = this.spare;
          this.spare = [];
          this.low = 0;
          this.width *= 2;
          return { done: false, data: merged };
        }
      }
    }
    return { done: false, data };
  }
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

class Walk {
  private scan = 0;
  private cycles = false;
  private cursor = NONE;
  private start = NONE;
  closed = false;
  halves: number[] = [];
  private visited: Uint8Array;

  constructor(edges: number) {
    this.visited = new Uint8Array(edges);
  }

  step(partner: Int32Array): boolean | undefined {
    for (let work = 0; work < BUDGET; work++) {
      if (this.cursor !== NONE) {
        const half = this.cursor;
        this.visited[half >> 1] = 1;
        this.halves.push(half);
        const next = partner[half ^ 1]!;
        this.cursor = next === NONE || this.visited[next >> 1] ? NONE : next;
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
      if (!this.visited[half >> 1] && (this.cycles || partner[half] === NONE)) {
        this.cursor = this.start = half;
        this.halves = [];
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

function comparePoints(a: readonly Point2[], b: readonly Point2[]): number {
  const length = Math.min(a.length, b.length);
  for (let index = 0; index < length; index++) {
    const order = a[index]![0] - b[index]![0] || a[index]![1] - b[index]![1];
    if (order !== 0) return order;
  }
  return a.length - b.length;
}

const sub = (a: Point2, b: Point2): Point2 => [a[0] - b[0], a[1] - b[1]];
const dot = (a: Point2, b: Point2): number => a[0] * b[0] + a[1] * b[1];
const cross = (a: Point2, b: Point2): number => a[0] * b[1] - a[1] * b[0];
const squared = (a: Point2): number => dot(a, a);

function turn(direction: Point2): number {
  const ratio = direction[0] / (Math.abs(direction[0]) + Math.abs(direction[1]));
  return direction[1] >= 0 ? 1 - ratio : 3 + ratio;
}

function simplify(points: readonly Point2[]): Point2[] {
  const kept = [points[0]!];
  let anchor = points[0]!;
  let window: [Point2, Point2] | undefined;
  let previous: Point2 = [0, 0];
  for (let index = 1; index < points.length; index++) {
    let offset = sub(points[index]!, anchor);
    if (window) {
      const inside = cross(window[0], offset) >= 0 && cross(offset, window[1]) >= 0;
      if (!(inside && squared(offset) > squared(previous) && dot(offset, previous) > 0)) {
        anchor = points[index - 1]!;
        kept.push(anchor);
        window = undefined;
        offset = sub(points[index]!, anchor);
      }
    }
    const distance = squared(offset);
    if (distance > SIMPLIFY * SIMPLIFY) {
      const [x, y] = offset;
      const reach = Math.sqrt(distance - SIMPLIFY * SIMPLIFY);
      const low: Point2 = [x * reach + y * SIMPLIFY, y * reach - x * SIMPLIFY];
      const high: Point2 = [x * reach - y * SIMPLIFY, y * reach + x * SIMPLIFY];
      window = window ? [cross(window[0], low) > 0 ? low : window[0], cross(window[1], high) < 0 ? high : window[1]] : [low, high];
    }
    previous = offset;
  }
  kept.push(points[points.length - 1]!);
  return kept;
}

function canonicalLoop(points: readonly Point2[]): Point2[] {
  const count = points.length;
  const low = points.reduce((best, point) => (comparePoints([point], [best]) < 0 ? point : best));
  const at = (start: number, step: number, offset: number) => points[(start + offset * step) % count]!;
  let best: [number, number] | undefined;
  for (let start = 0; start < count; start++) {
    if (points[start]![0] !== low[0] || points[start]![1] !== low[1]) continue;
    for (const step of [1, count - 1]) {
      let order = best ? 0 : -1;
      for (let offset = 1; best && order === 0 && offset < count; offset++) order = comparePoints([at(start, step, offset)], [at(best[0], best[1], offset)]);
      if (order < 0) best = [start, step];
    }
  }
  return points.map((_, offset) => at(best![0], best![1], offset));
}

/**
 * 🧼️ Turns classified segment soup into merged, healed and chained polylines in bounded steps.
 *
 * Endpoints snap to a 1/1024 px grid and endpoints at most two cells apart weld. A segment passes through
 * every welded vertex within two cells of its carrier line, so overlaps become identical edges.
 */
export class Cleanup {
  private phase: Phase = "collect";
  private cursor = 0;
  private tags: { rank: number; source: number }[] = [];
  private entries: Entry[] = [];
  private entrySort = new Sorter<Entry>();
  private ends = new Int32Array(0);
  private vertices: Point2[] = [];
  private welded = new Map<number, Map<number, number[]>>();
  private last: { x: number; y: number; vertex: number } | undefined;
  private minimum: Point2 = [0, 0];
  private maximum: Point2 = [0, 0];
  private cell = 1;
  private columns = 1;
  private grid = new Csr(0, 0);
  private pieces: Edge[] = [];
  private pieceSort = new Sorter<Edge>();
  private edges: Edge[] = [];
  private parents = new Int32Array(0);
  private lengths = new Float64Array(0);
  private adjacency = new Csr(0, 0);
  private partner = new Int32Array(0);
  private walk = new Walk(0);
  private chains: Chain[] = [];
  private order: number[] = [];
  private orderSort = new Sorter<number>();

  constructor(private readonly options: CleanupOptions) {}

  /** 📥️ Adds one segment; rejects degenerate, non-finite or out-of-range input and input after the first step. */
  insert(points: readonly [readonly [number, number], readonly [number, number]], lineClass: LineClass, source: number): boolean {
    if (this.phase !== "collect" || !points.every((point) => point.every((value) => Math.abs(value) <= COORDINATE_LIMIT))) return false;
    const [a, b] = points.map(([x, y]): Point2 => [Math.floor(x * SCALE + 0.5), Math.floor(y * SCALE + 0.5)]) as [Point2, Point2];
    if (a[0] === b[0] && a[1] === b[1]) return false;
    const slot = this.entries.length;
    this.entries.push({ x: a[0], y: a[1], slot }, { x: b[0], y: b[1], slot: slot + 1 });
    this.tags.push({ rank: CLASSES.indexOf(lineClass), source });
    return true;
  }

  /** ⏳️ Completed fraction of the pipeline, monotone across steps. */
  progress(): number {
    return PHASES.indexOf(this.phase) / (PHASES.length - 1);
  }

  /** 👟️ Performs one bounded unit of work. */
  step(): CleanupStep {
    switch (this.phase) {
      case "collect":
        this.ends = new Int32Array(this.entries.length);
        this.advance();
        break;
      case "sortPoints": {
        const sorted = this.entrySort.step(this.entries, (a, b) => a.x - b.x || a.y - b.y || a.slot - b.slot);
        this.entries = sorted.data;
        if (sorted.done) this.advance();
        break;
      }
      case "weld":
        this.weld();
        break;
      case "gridCount":
        this.each(this.vertices.length, (vertex) => this.grid.count(this.key(this.vertices[vertex]!)));
        break;
      case "gridPrefix":
        this.each(this.grid.starts.length, (key) => this.grid.prefix(key));
        break;
      case "gridFill":
        this.each(this.vertices.length, (vertex) => this.grid.fill(this.key(this.vertices[vertex]!), vertex));
        break;
      case "split":
        this.split();
        break;
      case "sortPieces": {
        const sorted = this.pieceSort.step(this.pieces, (a, b) => a.a - b.a || a.b - b.b || a.rank - b.rank || a.source - b.source);
        this.pieces = sorted.data;
        if (sorted.done) this.advance();
        break;
      }
      case "unique":
        this.each(this.pieces.length, (index) => {
          const piece = this.pieces[index]!;
          const last = this.edges[this.edges.length - 1];
          if (!last || last.a !== piece.a || last.b !== piece.b) this.edges.push(piece);
        });
        if (this.phaseIsNot("unique")) {
          this.parents = Int32Array.from({ length: this.vertices.length }, (_, index) => index);
          this.lengths = new Float64Array(this.vertices.length);
        }
        break;
      case "union":
        this.each(this.edges.length, (index) => {
          const a = this.root(this.edges[index]!.a), b = this.root(this.edges[index]!.b);
          this.parents[Math.max(a, b)] = Math.min(a, b);
        });
        break;
      case "measure":
        this.each(this.edges.length, (index) => {
          const edge = this.edges[index]!;
          this.lengths[this.root(edge.a)]! += this.length(edge);
        });
        if (this.phaseIsNot("measure")) this.pieces = [];
        break;
      case "compact":
        this.each(this.edges.length, (index) => {
          const edge = this.edges[index]!;
          if (this.lengths[this.root(edge.a)]! >= this.options.minimumLength) this.pieces.push(edge);
        });
        if (this.phaseIsNot("compact")) {
          this.edges = this.pieces;
          this.pieces = [];
          this.adjacency = new Csr(this.vertices.length, this.edges.length * 2);
        }
        break;
      case "degree":
        this.each(this.edges.length * 2, (half) => this.adjacency.count(this.vertex(half)));
        break;
      case "prefix":
        this.each(this.adjacency.starts.length, (key) => this.adjacency.prefix(key));
        break;
      case "fill":
        this.each(this.edges.length * 2, (index) => {
          const half = this.edges.length * 2 - 1 - index;
          this.adjacency.fill(this.vertex(half), half);
        });
        if (this.phaseIsNot("fill")) this.partner = new Int32Array(this.edges.length * 2).fill(NONE);
        break;
      case "pairCarriers":
        this.each(this.vertices.length, (vertex) => this.pair(this.incident(vertex), SMOOTH_COSINE));
        if (this.phaseIsNot("pairCarriers")) this.walk = new Walk(this.edges.length);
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
        this.each(this.vertices.length, (vertex) => {
          const compare = (a: number, b: number) => this.edges[a >> 1]!.rank - this.edges[b >> 1]!.rank || this.edges[a >> 1]!.source - this.edges[b >> 1]!.source;
          const halves = Array.from(this.incident(vertex)).sort(compare);
          for (let start = 0, end = 1; end <= halves.length; end++) {
            if (end < halves.length && compare(halves[start]!, halves[end]!) === 0) continue;
            this.pair(halves.slice(start, end), Infinity);
            start = end;
          }
        });
        if (this.phaseIsNot("pairChains")) this.walk = new Walk(this.edges.length);
        break;
      case "chain": {
        const walked = this.walk.step(this.partner);
        if (walked) this.chain();
        else if (walked === undefined) {
          this.order = Array.from({ length: this.chains.length }, (_, index) => index);
          this.advance();
        }
        break;
      }
      case "sortChains": {
        const sorted = this.orderSort.step(this.order, (i, j) => {
          const a = this.chains[i]!, b = this.chains[j]!;
          return a.rank - b.rank || a.source - b.source || comparePoints(a.points, b.points) || Number(a.closed) - Number(b.closed);
        });
        this.order = sorted.data;
        if (sorted.done) this.advance();
        break;
      }
      case "emit": {
        const index = this.order[this.cursor];
        if (index !== undefined) {
          this.cursor++;
          const chain = this.chains[index]!;
          const points = chain.points.map(([x, y]): Point2 => [x / SCALE, y / SCALE]);
          return { kind: "polyline", polyline: { class: CLASSES[chain.rank]!, source: chain.source, points, closed: chain.closed } };
        }
        this.advance();
        break;
      }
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
    if (this.entries.length > 0 || this.vertices.length > 0) {
      this.tags = [];
      this.entries = [];
      this.vertices = [];
      this.welded = new Map();
      this.ends = new Int32Array(0);
      this.grid = new Csr(0, 0);
      return false;
    }
    this.pieces = [];
    this.edges = [];
    this.parents = new Int32Array(0);
    this.lengths = new Float64Array(0);
    this.adjacency = new Csr(0, 0);
    this.partner = new Int32Array(0);
    this.walk = new Walk(0);
    this.order = [];
    this.entrySort = new Sorter();
    this.pieceSort = new Sorter();
    this.orderSort = new Sorter();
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
    this.each(this.entries.length, (index) => {
      const { x, y, slot } = this.entries[index]!;
      if (this.last && this.last.x === x && this.last.y === y) {
        this.ends[slot] = this.last.vertex;
        return;
      }
      let found = NONE;
      for (let column = (x - WELD) >> 2; column <= (x + WELD) >> 2; column++) {
        for (let row = (y - WELD) >> 2; row <= (y + WELD) >> 2; row++) {
          for (const vertex of this.welded.get(column)?.get(row) ?? []) {
            if ((found === NONE || vertex < found) && squared(sub(this.vertices[vertex]!, [x, y])) <= WELD_SQUARED) found = vertex;
          }
        }
      }
      if (found === NONE) {
        found = this.vertices.length;
        this.vertices.push([x, y]);
        let rows = this.welded.get(x >> 2);
        if (!rows) this.welded.set(x >> 2, (rows = new Map()));
        const bucket = rows.get(y >> 2);
        if (bucket) bucket.push(found);
        else rows.set(y >> 2, [found]);
        if (found === 0) {
          this.minimum = [x, y];
          this.maximum = [x, y];
        }
        this.minimum = [Math.min(this.minimum[0], x), Math.min(this.minimum[1], y)];
        this.maximum = [Math.max(this.maximum[0], x), Math.max(this.maximum[1], y)];
      }
      this.last = { x, y, vertex: found };
      this.ends[slot] = found;
    });
    if (this.phaseIsNot("weld")) {
      const count = Math.max(this.vertices.length, 1);
      const width = Math.max(this.maximum[0] - this.minimum[0], 0) + 1, height = Math.max(this.maximum[1] - this.minimum[1], 0) + 1;
      this.cell = Math.max(Math.ceil(Math.sqrt((width * height) / count)), 64);
      while ((Math.floor(width / this.cell) + 1) * (Math.floor(height / this.cell) + 1) > 4 * count + 1024) this.cell *= 2;
      this.columns = Math.floor(width / this.cell) + 1;
      this.grid = new Csr(this.columns * (Math.floor(height / this.cell) + 1), this.vertices.length);
    }
  }

  private key([x, y]: Point2): number {
    return Math.floor((y - this.minimum[1]) / this.cell) * this.columns + Math.floor((x - this.minimum[0]) / this.cell);
  }

  private split(): void {
    let work = 0;
    while (work < BUDGET && this.cursor < this.tags.length) {
      const first = this.ends[2 * this.cursor]!, second = this.ends[2 * this.cursor + 1]!;
      const { rank, source } = this.tags[this.cursor]!;
      this.cursor++;
      work++;
      if (first === second) continue;
      const a = this.vertices[first]!, b = this.vertices[second]!;
      const direction = sub(b, a);
      const square = squared(direction);
      const limit = WELD_SQUARED * square;
      const major = Math.abs(b[1] - a[1]) > Math.abs(b[0] - a[0]) ? 1 : 0;
      const minor = major === 0 ? 1 : 0;
      const [from, to] = a[major] <= b[major] ? [a, b] : [b, a];
      const slope = (to[minor] - from[minor]) / (to[major] - from[major]);
      const size: Point2 = [this.columns, (this.grid.starts.length - 1) / this.columns];
      const cellOf = (value: number, axis: 0 | 1) => Math.min(Math.max(Math.floor((value - this.minimum[axis]) / this.cell), 0), size[axis] - 1);
      const hits: [number, number][] = [];
      for (let column = cellOf(from[major] - WELD, major); column <= cellOf(to[major] + WELD, major); column++) {
        const low = Math.max(this.minimum[major] + column * this.cell - WELD, from[major]);
        const high = Math.min(this.minimum[major] + (column + 1) * this.cell + WELD, to[major]);
        const start = from[minor] + slope * (low - from[major]), end = from[minor] + slope * (high - from[major]);
        const last = cellOf(Math.ceil(Math.max(start, end)) + 2 * WELD, minor);
        for (let row = cellOf(Math.floor(Math.min(start, end)) - 2 * WELD, minor); row <= last; row++) {
          const key = major === 0 ? row * this.columns + column : column * this.columns + row;
          for (let item = this.grid.starts[key]!; item < this.grid.starts[key + 1]!; item++) {
            const vertex = this.grid.items[item]!;
            work++;
            if (vertex === first || vertex === second) continue;
            const offset = sub(this.vertices[vertex]!, a);
            const along = dot(offset, direction);
            const across = cross(direction, offset);
            if (along > 0 && along < square && across * across <= limit) hits.push([along, vertex]);
          }
          work++;
        }
      }
      hits.sort((x, y) => x[0] - y[0] || x[1] - y[1]);
      let previous = first;
      for (let index = 0; index <= hits.length; index++) {
        const next = hits[index]?.[1] ?? second;
        this.pieces.push({ a: Math.min(previous, next), b: Math.max(previous, next), rank, source });
        previous = next;
      }
    }
    if (this.cursor === this.tags.length) this.advance();
  }

  private root(vertex: number): number {
    const parents = this.parents;
    while (parents[vertex] !== vertex) vertex = parents[vertex] = parents[parents[vertex]!]!;
    return vertex;
  }

  private length(edge: Edge): number {
    return Math.sqrt(squared(sub(this.vertices[edge.b]!, this.vertices[edge.a]!))) / SCALE;
  }

  private vertex(half: number): number {
    const edge = this.edges[half >> 1]!;
    return half & 1 ? edge.b : edge.a;
  }

  private incident(vertex: number): Int32Array {
    return this.adjacency.items.subarray(this.adjacency.starts[vertex]!, this.adjacency.starts[vertex + 1]!);
  }

  private pair(halves: ArrayLike<number>, limit: number): void {
    const count = halves.length;
    if (count < 2) return;
    const directions = Array.from(halves, (half) => sub(this.vertices[this.vertex(half ^ 1)]!, this.vertices[this.vertex(half)]!));
    const score = (i: number, j: number) => dot(directions[i]!, directions[j]!) / Math.sqrt(squared(directions[i]!) * squared(directions[j]!));
    const candidates: [number, number, number][] = [];
    if (count <= HIGH_DEGREE) {
      for (let i = 0; i < count; i++) for (let j = i + 1; j < count; j++) candidates.push([score(i, j), i, j]);
    } else {
      const around = directions.map((_, index) => index).sort((i, j) => turn(directions[i]!) - turn(directions[j]!) || i - j);
      const half = Math.floor(count / 2);
      for (let index = 0; index < half; index++) {
        const i = around[index]!, j = around[index + half]!;
        candidates.push([score(i, j), Math.min(i, j), Math.max(i, j)]);
      }
    }
    candidates.sort(compareKeys);
    for (const [value, i, j] of candidates) {
      const a = halves[i]!, b = halves[j]!;
      if (value <= limit && this.partner[a] === NONE && this.partner[b] === NONE) {
        this.partner[a] = b;
        this.partner[b] = a;
      }
    }
  }

  private heal(): void {
    const { halves, closed } = this.walk;
    const runs: Run[] = [];
    for (let index = 0; index < halves.length; index++) {
      const edge = this.edges[halves[index]! >> 1]!;
      const length = this.length(edge);
      const run = runs[runs.length - 1];
      if (run && run.rank === edge.rank) {
        run.count++;
        run.length += length;
      } else runs.push({ rank: edge.rank, length, start: index, count: 1, previous: NONE, next: NONE, version: 0 });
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
      for (let offset = 0; offset < run.count; offset++) this.edges[halves[(run.start + offset) % halves.length]! >> 1]!.rank = left.rank;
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
    const { halves, closed } = this.walk;
    const edge = this.edges[halves[0]! >> 1]!;
    let points = halves.map((half) => this.vertices[this.vertex(half)]!);
    if (closed) {
      const low = points.reduce((best, point) => (comparePoints([point], [best]) < 0 ? point : best));
      let anchor = 0;
      for (let index = 1; index < points.length; index++) {
        const order = squared(sub(points[index]!, low)) - squared(sub(points[anchor]!, low));
        if (order > 0 || (order === 0 && comparePoints([points[index]!], [points[anchor]!]) < 0)) anchor = index;
      }
      points = [...points.slice(anchor), ...points.slice(0, anchor), points[anchor]!];
    } else points.push(this.vertices[this.vertex(halves[halves.length - 1]! ^ 1)]!);
    let kept = simplify(points);
    if (closed) {
      kept.pop();
      kept = canonicalLoop(kept);
    } else if (comparePoints([...kept].reverse(), kept) < 0) kept.reverse();
    this.chains.push({ rank: edge.rank, source: edge.source, points: kept, closed });
  }
}
