/** 🗺️ Exact, merged and seam-free visible fill regions of projected triangles; the TypeScript twin of the projection crate's `regions` module. */

import { Cells, Ints, Pairs } from "../🧺️flat-lists/🟦️.ts";

export type Point2 = readonly [number, number];
export type Point3 = readonly [number, number, number];
/** 🧩️ One edge-connected area of one paint; the first loop is its outline, further loops are holes. */
export type Region = { layer: number; paint: number; loops: [number, number][][] };
/** 🛏️ A path under the opaque fills of one target layer and one colour range, against anti-aliasing seams. */
export type Backing = { target: number; color: number; loops: [number, number][][] };
/** 🎨️ Target layer and `0xRRGGBB` colour of one opaque paint. */
export type BackingPaint = { target: number; color: number };
export type RegionStep = { state: "pending" } | { state: "finished"; regions: Region[]; backings: Backing[] };

type Pixel = [number, number];
type Grid = { half: Pixel; count: number };
type Label = { opaque: number; sheets: number[] };
/** 🔁️ One closed loop on the pixel grid: x and y alternate. */
type Loop = number[];

const SCALE = 1024;
const MAX_DIMENSION = 32768;
const STEP_WORK = 4096;
const LEVELS = [256, 128, 64, 32, 16, 8, 4] as const;
/** 🥇️ Depths within this share of the drawing's depth range are equal; then the surface first in document order is in front. */
export const DEPTH_TOLERANCE = 2 ** -20;
const NONE = -1;
/** 🔂️ Half-edges up to which the ray of a face without holes looks at its own border only. */
const RAY_BORDER = 64;
const ROUNDING_MARGIN = 1e-6;
/** 🪣️ Colours whose channels share their upper four bits have one backing, at most 8/255 from each of them. */
const BUCKETS = 4096;
const bucket = ({ target, color }: BackingPaint) => target * BUCKETS + (((color >> 20) & 15) << 8) + (((color >> 12) & 15) << 4) + ((color >> 4) & 15);
/** 📌️ Squared grid distance within which a segment passes through the end of another one: the rounding of both cannot separate more. */
const JUNCTION_SQUARED = 2.25;

/** 🚶️ Work of one published region or of one step along the border of a backing. */
const REGION_WORK = 16;
const RIM_WORK = 2;
/** 🧮️ Cells a surface may take at its level: long thin ones then lie in small cells along their length. */
const SURFACE_CELLS = 10;
/** 🛋️ Cells to make room for per expected surface. */
const CELL_ROOM = 6;
const DEPTH_BUCKETS = 1024;
/** 🔎️ Borders up to which the outline of a backing is gathered region by region; beyond, one scan is cheaper. */
const GATHERED = 1024;

const column = (grid: Grid, value: number, axis: 0 | 1) =>
  Math.min(Math.floor(Math.max(0, ((value + grid.half[axis]) / (2 * grid.half[axis])) * grid.count)), grid.count - 1);
const low = (grid: Grid, index: number, axis: 0 | 1) => (index * 2 * grid.half[axis]) / grid.count - grid.half[axis];
const compare = (a: number, b: number) => (a < b ? -1 : a > b ? 1 : 0);

const STRIDE = 16;
const DEPTHS = 6;
const PLANE = 9;
const AREA = 14;
const NEAR = 15;

/** 🗺️ Surfaces in a hierarchy of grids, each in the cells its outline covers; every cell runs from front to back by depth bucket. */
class SurfaceIndex {
  /** 📐️ Per surface: snapped corners, their depths, the plane of the unsnapped ones (corner, depth, slopes; `NaN` when seen edge-on), area, nearest depth. */
  private values: Float64Array;
  private readonly paints = new Ints();
  private readonly orders = new Ints();
  private readonly levels = new Ints();
  private readonly covered: Ints;
  private readonly ends = new Ints();
  private sorted = new Int32Array(0);
  private starts: (Int32Array | undefined)[] = LEVELS.map(() => undefined);
  private items: (Int32Array | undefined)[] = LEVELS.map(() => undefined);
  private bucket = 1;
  private pass = 0;
  private at = 0;
  nearest = Infinity;
  farthest = -Infinity;
  found = 0;
  hitDepths = new Float64Array(16);
  hitPaints = new Int32Array(16);
  hitOrders = new Int32Array(16);

  constructor(expected: number) {
    this.values = new Float64Array(Math.max(64, expected) * STRIDE);
    this.covered = new Ints(Math.max(64, expected) * CELL_ROOM);
  }

  get count(): number {
    return this.paints.length;
  }

  insert(half: Pixel, ax: number, ay: number, az: number, bx: number, by: number, bz: number, cx: number, cy: number, cz: number, paint: number, order: number) {
    if (!Number.isFinite(ax + ay + az + bx + by + bz + cx + cy + cz)) return;
    const px = Math.floor(ax * SCALE + 0.5), py = Math.floor(ay * SCALE + 0.5), qx = Math.floor(bx * SCALE + 0.5), qy = Math.floor(by * SCALE + 0.5), rx = Math.floor(cx * SCALE + 0.5), ry = Math.floor(cy * SCALE + 0.5);
    const area = (qx - px) * (ry - py) - (qy - py) * (rx - px);
    const left = Math.min(px, qx, rx), right = Math.max(px, qx, rx), top = Math.min(py, qy, ry), bottom = Math.max(py, qy, ry);
    if (area === 0 || right < -half[0] || left > half[0] || bottom < -half[1] || top > half[1]) return;
    const id = this.paints.push(paint);
    this.orders.push(order);
    if (id * STRIDE === this.values.length) {
      const larger = new Float64Array(Math.max(64 * STRIDE, this.values.length * 2));
      larger.set(this.values);
      this.values = larger;
    }
    const { values } = this, at = id * STRIDE;
    values[at] = px; values[at + 1] = py; values[at + 2] = qx; values[at + 3] = qy; values[at + 4] = rx; values[at + 5] = ry;
    values[at + DEPTHS] = az; values[at + DEPTHS + 1] = bz; values[at + DEPTHS + 2] = cz;
    const det = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if (det === 0) values[at + PLANE] = NaN;
    else {
      values[at + PLANE] = ax * SCALE;
      values[at + PLANE + 1] = ay * SCALE;
      values[at + PLANE + 2] = az;
      values[at + PLANE + 3] = ((bz - az) * (cy - ay) - (cz - az) * (by - ay)) / det / SCALE;
      values[at + PLANE + 4] = ((cz - az) * (bx - ax) - (bz - az) * (cx - ax)) / det / SCALE;
    }
    const near = Math.min(az, bz, cz);
    values[at + AREA] = area;
    values[at + NEAR] = det === 0 ? -Infinity : near;
    this.nearest = Math.min(this.nearest, near);
    this.farthest = Math.max(this.farthest, az, bz, cz);
    const wide = (right - left) / (2 * half[0]), high = (bottom - top) / (2 * half[1]), share = Math.abs(area) / (8 * half[0] * half[1]);
    let level = 0;
    while (level + 1 < LEVELS.length && (share * LEVELS[level]! + wide + high) * LEVELS[level]! + 1 > SURFACE_CELLS) level++;
    this.levels.push(level);
    this.cover(half, at, LEVELS[level]!);
    this.ends.push(this.covered.length);
  }

  /** 🧇️ Lists the grid cells of one surface, widened by one unit of the snap grid. */
  private cover(half: Pixel, at: number, count: number) {
    const { values } = this, sx = count / (2 * half[0]), sy = count / (2 * half[1]);
    const cell = (value: number) => Math.min(count - 1, Math.max(0, Math.floor(value)));
    const left = cell((Math.min(values[at]!, values[at + 2]!, values[at + 4]!) - 1 + half[0]) * sx), right = cell((Math.max(values[at]!, values[at + 2]!, values[at + 4]!) + 1 + half[0]) * sx);
    for (let column = left; column <= right; column++) {
      const from = column === 0 ? -Infinity : column / sx - half[0] - 1, to = column === count - 1 ? Infinity : (column + 1) / sx - half[0] + 1;
      let top = Infinity, bottom = -Infinity;
      for (let side = 0; side < 3; side++) {
        const other = side === 2 ? 0 : side + 1;
        const x0 = values[at + 2 * side]!, y0 = values[at + 2 * side + 1]!, x1 = values[at + 2 * other]!, y1 = values[at + 2 * other + 1]!;
        if (Math.max(x0, x1) < from || Math.min(x0, x1) > to) continue;
        let start = y0, end = y1;
        if (x0 !== x1) {
          start = y0 + ((Math.max(from, Math.min(x0, x1)) - x0) / (x1 - x0)) * (y1 - y0);
          end = y0 + ((Math.min(to, Math.max(x0, x1)) - x0) / (x1 - x0)) * (y1 - y0);
        }
        top = Math.min(top, start, end);
        bottom = Math.max(bottom, start, end);
      }
      if (top > bottom) continue;
      const last = cell((bottom + 1 + half[1]) * sy);
      for (let row = cell((top - 1 + half[1]) * sy); row <= last; row++) this.covered.push(row * count + column);
    }
  }

  private bucketOf(id: number): number {
    return Math.min(DEPTH_BUCKETS, Math.max(0, Math.floor((this.values[id * STRIDE + NEAR]! - this.nearest) / this.bucket)));
  }

  /** 🏗️ Sorts the surfaces into depth buckets and lays out the cells in bounded steps; true once they can be searched. */
  prepare(): boolean {
    const { count } = this;
    if (this.pass === 0) {
      if (count === 0) return true;
      this.bucket = (this.farthest - this.nearest) / DEPTH_BUCKETS || 1;
      const starts = new Int32Array(DEPTH_BUCKETS + 2);
      for (let id = 0; id < count; id++) starts[this.bucketOf(id) + 1]!++;
      for (let at = 1; at < starts.length; at++) starts[at]! += starts[at - 1]!;
      this.sorted = new Int32Array(count);
      for (let id = 0; id < count; id++) this.sorted[starts[this.bucketOf(id)]!++] = id;
      this.pass = 1;
      return false;
    }
    if (this.pass > 2) return true;
    const cells = this.covered.data, ends = this.ends.data;
    const stop = Math.min(count, this.at + STEP_WORK);
    for (; this.at < stop; this.at++) {
      const id = this.sorted[this.at]!, level = this.levels.data[id]!;
      const starts = (this.starts[level] ??= new Int32Array(LEVELS[level]! ** 2 + 1)), items = this.items[level];
      for (let at = id === 0 ? 0 : ends[id - 1]!, end = ends[id]!; at < end; at++) {
        if (items) items[starts[cells[at]!]!++] = id;
        else starts[cells[at]!]!++;
      }
    }
    if (this.at < count) return false;
    for (const [level, starts] of this.starts.entries()) {
      if (!starts) continue;
      if (this.pass === 1) {
        let total = 0;
        for (let cell = 0; cell < starts.length; cell++) {
          const size = starts[cell]!;
          starts[cell] = total;
          total += size;
        }
        this.items[level] = new Int32Array(total);
      } else {
        starts.copyWithin(1, 0, starts.length - 1);
        starts[0] = 0;
      }
    }
    this.at = 0;
    this.pass++;
    return false;
  }

  /** 🔭️ Collects the surfaces under a point down to `reach`; with `front` only as deep as the nearest one found so far allows. */
  collect(half: Pixel, x: number, y: number, tolerance: number, reach: number, front: boolean): number {
    this.found = 0;
    let work = 0, cutoff = reach, nearest = Infinity;
    const { values } = this;
    for (let level = 0; level < LEVELS.length; level++) {
      const starts = this.starts[level], items = this.items[level];
      if (!starts || !items) continue;
      const grid = { half, count: LEVELS[level]! };
      const key = column(grid, y, 1) * grid.count + column(grid, x, 0);
      for (let item = starts[key]!, end = starts[key + 1]!; item < end; item++) {
        const id = items[item]!, at = id * STRIDE, near = values[at + NEAR]!;
        if (near > cutoff) {
          if (near - cutoff > this.bucket) break;
          continue;
        }
        work++;
        const area = values[at + AREA]!, sign = area > 0 ? 1 : -1;
        const px = values[at]!, py = values[at + 1]!, qx = values[at + 2]!, qy = values[at + 3]!, rx = values[at + 4]!, ry = values[at + 5]!;
        const first = ((rx - qx) * (y - qy) - (ry - qy) * (x - qx)) * sign;
        if (first < -1e-6 * (Math.abs(rx - qx) + Math.abs(ry - qy))) continue;
        const second = ((px - rx) * (y - ry) - (py - ry) * (x - rx)) * sign;
        if (second < -1e-6 * (Math.abs(px - rx) + Math.abs(py - ry))) continue;
        const third = ((qx - px) * (y - py) - (qy - py) * (x - px)) * sign;
        if (third < -1e-6 * (Math.abs(qx - px) + Math.abs(qy - py))) continue;
        const az = values[at + DEPTHS]!, bz = values[at + DEPTHS + 1]!, cz = values[at + DEPTHS + 2]!, planeX = values[at + PLANE]!;
        const depth = planeX === planeX
          ? Math.min(Math.max(values[at + PLANE + 2]! + values[at + PLANE + 3]! * (x - planeX) + values[at + PLANE + 4]! * (y - values[at + PLANE + 1]!), Math.min(az, bz, cz)), Math.max(az, bz, cz))
          : (first * az + second * bz + third * cz) / Math.abs(area);
        if (front) {
          nearest = Math.min(nearest, depth);
          cutoff = nearest + tolerance;
          if (depth > cutoff) continue;
        }
        if (this.found === this.hitDepths.length) this.widen();
        this.hitDepths[this.found] = depth;
        this.hitPaints[this.found] = this.paints.data[id]!;
        this.hitOrders[this.found++] = this.orders.data[id]!;
      }
    }
    return work;
  }

  private widen() {
    const depths = new Float64Array(2 * this.found), paints = new Int32Array(2 * this.found), orders = new Int32Array(2 * this.found);
    depths.set(this.hitDepths);
    paints.set(this.hitPaints);
    orders.set(this.hitOrders);
    [this.hitDepths, this.hitPaints, this.hitOrders] = [depths, paints, orders];
  }

  release() {
    for (const list of [this.paints, this.orders, this.levels, this.covered, this.ends]) list.release();
    this.values = new Float64Array(0);
    this.sorted = new Int32Array(0);
    this.starts = [];
    this.items = [];
  }
}

/** 🔀️ One coordinate of the hot pixel of a proper crossing; touching and overlapping ends are hot pixels already. */
function crossed(from: number, to: number, numerator: number, denominator: number): number {
  const delta = to - from;
  const estimate = from + (numerator / denominator) * delta + 0.5;
  const rounded = Math.floor(estimate);
  if (estimate - rounded > ROUNDING_MARGIN && rounded + 1 - estimate > ROUNDING_MARGIN) return rounded;
  const top = 2n * (BigInt(from) * BigInt(denominator) + BigInt(numerator) * BigInt(delta)) + BigInt(denominator);
  const bottom = 2n * BigInt(denominator);
  return Number(top / bottom - (top % bottom < 0n ? 1n : 0n));
}

/** 🔥️ Whether a segment meets the half-open unit square around a grid point. */
function touches(ax: number, ay: number, bx: number, by: number, x: number, y: number): boolean {
  let lowTop = 0, lowBottom = 1, lowOpen = false, highTop = 1, highBottom = 1, highOpen = false;
  for (let axis = 0; axis < 2; axis++) {
    const from = 2 * (axis === 0 ? ax : ay), delta = 2 * (axis === 0 ? bx - ax : by - ay), centre = 2 * (axis === 0 ? x : y);
    const min = centre - 1, max = centre + 1;
    if (delta === 0) {
      if (from < min || from >= max) return false;
      continue;
    }
    const enter = delta > 0 ? min - from : from - max, leave = delta > 0 ? max - from : from - min, length = Math.abs(delta);
    const later = compare(enter * lowBottom, lowTop * length);
    if (later > 0 || (later === 0 && delta < 0)) {
      lowTop = enter;
      lowBottom = length;
      lowOpen = delta < 0;
    }
    const sooner = compare(leave * highBottom, highTop * length);
    if (sooner < 0 || (sooner === 0 && delta > 0)) {
      highTop = leave;
      highBottom = length;
      highOpen = delta > 0;
    }
  }
  const order = compare(lowTop * highBottom, highTop * lowBottom);
  return order < 0 || (order === 0 && !lowOpen && !highOpen);
}

/** 🧲️ Whether a grid point lies strictly along a segment and no farther from it than a snapped T-junction. */
function grazes(ax: number, ay: number, bx: number, by: number, x: number, y: number): boolean {
  const dx = bx - ax, dy = by - ay, ox = x - ax, oy = y - ay;
  const along = ox * dx + oy * dy, square = dx * dx + dy * dy, across = dx * oy - dy * ox;
  return along > 0 && along < square && across * across <= JUNCTION_SQUARED * square;
}

function loopArea(loop: Loop): number {
  const x = loop[0]!, y = loop[1]!;
  let sum = 0;
  for (let at = 0; at < loop.length; at += 2) {
    const next = at + 2 === loop.length ? 0 : at + 2;
    sum += (loop[at]! - x) * (loop[next + 1]! - y) - (loop[at + 1]! - y) * (loop[next]! - x);
  }
  return sum;
}

function compareLoop(a: Loop, b: Loop): number {
  const length = Math.min(a.length, b.length);
  for (let at = 0; at < length; at++) if (a[at] !== b[at]) return a[at]! - b[at]!;
  return a.length - b.length;
}

function compareLoops(a: Loop[], b: Loop[]): number {
  for (let index = 0; index < Math.min(a.length, b.length); index++) {
    const order = compareLoop(a[index]!, b[index]!);
    if (order) return order;
  }
  return a.length - b.length;
}

/** 🔄️ The loop from its lowest corner on. */
function rotated(loop: Loop): Loop {
  let first = 0;
  for (let at = 2; at < loop.length; at += 2) if (loop[at]! < loop[first]! || (loop[at] === loop[first] && loop[at + 1]! < loop[first + 1]!)) first = at;
  return first === 0 ? loop : loop.slice(first).concat(loop.slice(0, first));
}

/** 🧾️ One region still on the pixel grid. */
type Published = { layer: number; paint: number; loops: Loop[] };

const compareRegions = (a: Published, b: Published) => a.layer - b.layer || a.paint - b.paint || compareLoops(a.loops, b.loops);

function pixels(loop: Loop): [number, number][] {
  const points: [number, number][] = new Array(loop.length / 2);
  for (let index = 0; index < points.length; index++) points[index] = [loop[2 * index]! / SCALE, loop[2 * index + 1]! / SCALE];
  return points;
}

/** 🫧️ The colours on the borders of one colour range and the regions on both sides of them. */
type Seam = { low: number[]; high: number[]; neighbours: Set<number> };

type Phase = "cross" | "route" | "star" | "trace" | "nest" | "index" | "label" | "keep" | "join" | "outline" | "adjoin" | "rim" | "publish" | "emit" | "done";
const STAGES: Phase[] = ["cross", "route", "star", "trace", "nest", "index", "label", "keep", "join"];
const EMPTY = new Int32Array(0);

/** 🧱️ Incremental builder of the visible fill regions of one drawing. */
export class Regions {
  private readonly half: Pixel;
  private readonly opaque: SurfaceIndex;
  private readonly translucent = new SurfaceIndex(0);
  private order = 0;
  /** ✏️ Four coordinates per segment, and whether its ends lie on other boundaries. */
  private readonly segments = new Ints(256);
  private readonly junctions = new Ints();
  private phase: Phase = "cross";
  private at = 0;
  private layer = 0;
  private grid: Grid;
  private segmentCells = new Cells(0);
  private stamps = EMPTY;
  private readonly vertices = new Pairs();
  private ending = new Ints();
  private vertexCells = new Cells(0);
  private readonly edges = new Pairs();
  private edgeCells = new Cells(0);
  /** 🛤️ `edgeCells` laid out in one run per cell, for the rays of `label`: edge, then the x and y of its lower and its upper vertex. */
  private rayStarts = EMPTY;
  private rays = EMPTY;
  /** 🕳️ Which outer cycles have holes. */
  private holed = new Uint8Array(0);
  private readonly scratch = new Ints();
  private touched: number[] = [];
  private keys: number[] = [];
  private starStarts = EMPTY;
  private stars = EMPTY;
  /** ⏭️ The half-edge after each half-edge around the face on its left. */
  private nexts = EMPTY;
  private cycleOf = EMPTY;
  private readonly starts = new Ints();
  private areas = new Float64Array(64);
  private readonly leftmost = new Ints();
  private readonly samples = new Ints();
  private readonly parents = new Ints();
  private readonly labelled = new Ints();
  private walking = NONE;
  private labels: Label[] = [{ opaque: NONE, sheets: [] }];
  private readonly plainLabels = new Map<number, number>([[NONE, 0]]);
  private readonly sheetLabels = new Map<string, number>();
  private degrees = EMPTY;
  private around = EMPTY;
  private layers = 1;
  private components = EMPTY;
  /** 🖌️ The paint on each cycle's side in the present layer. */
  private painted = EMPTY;
  private visited = new Uint8Array(0);
  private seen = EMPTY;
  private readonly loops = new Map<number, Loop[]>();
  private pending: [number, Loop[]][] = [];
  /** 🌲️ Binary heap of the published regions in (layer, paint, loops) order, so that ordering them never blocks. */
  private readonly regions: Published[] = [];
  private emitted: Region[] = [];

  private backed?: { paints: (BackingPaint | undefined)[]; acrossTargets: boolean };
  private readonly seams = new Map<number, Seam>();
  private readonly borders = new Ints();
  private rimKeys: number[] = [];
  private rimIndex = 0;
  private rimStage: "gauge" | "gather" | "scan" | "walk" = "gauge";
  private rimSuffix = false;
  private rimAt = 0;
  private rimStarts = EMPTY;
  private rimHalf = NONE;
  /** 🧭️ Per cycle its painted region and colour range, per region its borders, and per range the borders of everything from it on. */
  private regionOf = EMPTY;
  private rangeOf = EMPTY;
  private borderStarts = EMPTY;
  private bordersOf = EMPTY;
  private suffixSizes = EMPTY;
  private members = EMPTY;
  private walked = EMPTY;
  private rimPoints: Loop = [];
  private rimLoops: Loop[] = [];
  private backings: Backing[] = [];

  /** 📏️ `expected` is the number of opaque surfaces to make room for at once. */
  constructor(width: number, height: number, expected = 0) {
    this.opaque = new SurfaceIndex(expected);
    if (!(width >= 0 && height >= 0 && width <= MAX_DIMENSION && height <= MAX_DIMENSION)) throw new RangeError("viewport exceeds the exact snap grid");
    const x = Math.trunc(width) * 512, y = Math.trunc(height) * 512;
    this.half = [x, y];
    this.grid = { half: this.half, count: 1 };
    if (!(x > 0 && y > 0)) this.phase = "done";
    this.segment(-x, -y, x, -y, 0);
    this.segment(x, -y, x, y, 0);
    this.segment(x, y, -x, y, 0);
    this.segment(-x, y, -x, -y, 0);
  }

  private segment(ax: number, ay: number, bx: number, by: number, junction: number) {
    this.segments.push(ax);
    this.segments.push(ay);
    this.segments.push(bx);
    this.segments.push(by);
    this.junctions.push(junction);
  }

  /** 🫗️ Asks for backings; `paints[paint]` describes each opaque paint, `acrossTargets` when no line covers layer borders. */
  back(paints: (BackingPaint | undefined)[], acrossTargets: boolean) {
    this.backed = { paints, acrossTargets };
  }

  /** 🧊️ Adds an opaque triangle in centred pixels with depth; smaller depth is nearer. */
  addSurface([a, b, c]: readonly [Point3, Point3, Point3], paint: number) {
    this.addCorners(a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], paint, false);
  }

  /** 🫧️ Adds a transparent triangle; it forms layers above the opaque regions. */
  addTranslucent([a, b, c]: readonly [Point3, Point3, Point3], paint: number) {
    this.addCorners(a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], paint, true);
  }

  /** 🔺️ Adds an opaque or transparent triangle by its nine coordinates. */
  addCorners(ax: number, ay: number, az: number, bx: number, by: number, bz: number, cx: number, cy: number, cz: number, paint: number, translucent: boolean) {
    (translucent ? this.translucent : this.opaque).insert(this.half, ax, ay, az, bx, by, bz, cx, cy, cz, paint, this.order++);
  }

  /** ✂️ Adds a segment at which the visible paint may change; `junction` says that its ends lie on other boundaries. */
  addBoundary([p, q]: readonly [Point2 | Point3, Point2 | Point3], junction = false) {
    if (this.phase !== "done" && !(this.phase === "cross" && this.at === 0)) throw new Error("boundaries precede the first step");
    if (!(Number.isFinite(p[0]) && Number.isFinite(p[1]) && Number.isFinite(q[0]) && Number.isFinite(q[1]))) return;
    const fromX = p[0] * SCALE, fromY = p[1] * SCALE, deltaX = q[0] * SCALE - fromX, deltaY = q[1] * SCALE - fromY;
    const [limitX, limitY] = this.half;
    let start = 0, end = 1;
    if (deltaX === 0) {
      if (Math.abs(fromX) > limitX) return;
    } else {
      const a = (-limitX - fromX) / deltaX, b = (limitX - fromX) / deltaX;
      start = Math.max(start, Math.min(a, b));
      end = Math.min(end, Math.max(a, b));
    }
    if (deltaY === 0) {
      if (Math.abs(fromY) > limitY) return;
    } else {
      const a = (-limitY - fromY) / deltaY, b = (limitY - fromY) / deltaY;
      start = Math.max(start, Math.min(a, b));
      end = Math.min(end, Math.max(a, b));
    }
    if (start > end) return;
    const snap = (value: number, limit: number) => Math.min(Math.max(Math.floor(value + 0.5), -limit), limit) + 0;
    const ax = snap(fromX + start * deltaX, limitX), ay = snap(fromY + start * deltaY, limitY), bx = snap(fromX + end * deltaX, limitX), by = snap(fromY + end * deltaY, limitY);
    if (ax === bx && ay === by) return;
    this.segment(ax, ay, bx, by, Number(junction));
  }

  /** 📊️ Coarse completed share between zero and one. */
  progress(): number {
    if (this.phase === "done" || this.phase === "emit") return 1;
    const edges = this.edges.length, segments = this.junctions.length, cycles = this.starts.length;
    const stage = this.phase === "join" ? 0 : this.phase === "outline" ? 1 : this.phase === "adjoin" || this.phase === "rim" || this.phase === "publish" ? 2 : -1;
    const layered = stage >= 0;
    const at = layered ? (this.layer * 3 + stage) * edges + (this.phase === "rim" ? edges : this.phase === "publish" ? 0 : this.phase === "outline" ? this.at / 2 : this.at) : this.at;
    const all = this.layers * 3 * edges;
    const total = { cross: segments, route: segments, star: this.vertices.length, trace: 2 * edges, nest: cycles, index: 1, label: cycles, keep: edges, join: all, outline: all, adjoin: all, rim: all, publish: all, emit: 1, done: 1 }[this.phase];
    return (STAGES.indexOf(layered ? "join" : this.phase) + at / Math.max(1, total)) / STAGES.length;
  }

  /** 🪜️ Advances by a bounded amount of work and hands out the regions once. */
  step(): RegionStep {
    let work = 0;
    while (work < STEP_WORK) {
      switch (this.phase) {
        case "cross": work += this.cross(); break;
        case "route": work += this.route(); break;
        case "star": work += this.star(); break;
        case "trace": work += this.trace(); break;
        case "nest": work += this.nest(); break;
        case "index": work += this.prepare(); break;
        case "label": work += this.label(); break;
        case "keep": work += this.keep(); break;
        case "join": work += this.join(); break;
        case "outline": work += this.outline(); break;
        case "adjoin": work += this.adjoin(); break;
        case "rim": work += this.rim(); break;
        case "publish": work += this.publish(); break;
        case "emit": work += this.emit(); break;
        case "done": return this.finish();
      }
    }
    return { state: "pending" };
  }

  private enter(phase: Phase) {
    this.phase = phase;
    this.at = 0;
  }

  /** 🧇️ Lists the grid cells along a segment into `scratch`. */
  private cover(ax: number, ay: number, bx: number, by: number) {
    const { grid, scratch } = this;
    scratch.length = 0;
    const left = Math.min(ax, bx), right = Math.max(ax, bx), last = column(grid, right + 1, 0);
    for (let x = column(grid, left - 1, 0); x <= last; x++) {
      let from = ay, to = by;
      if (ax !== bx) {
        from = ay + ((Math.min(Math.max(low(grid, x, 0) - 1, left), right) - ax) * (by - ay)) / (bx - ax);
        to = ay + ((Math.min(Math.max(low(grid, x + 1, 0) + 1, left), right) - ax) * (by - ay)) / (bx - ax);
      }
      const end = column(grid, Math.max(from, to) + 1, 1);
      for (let y = column(grid, Math.min(from, to) - 1, 1); y <= end; y++) scratch.push(y * grid.count + x);
    }
  }

  private vertex(x: number, y: number): number {
    const id = this.vertices.add(x, y);
    if (id >= 0) return id;
    this.ending.push(0);
    this.vertexCells.push(column(this.grid, y, 1) * this.grid.count + column(this.grid, x, 0), ~id);
    return ~id;
  }

  private cross(): number {
    const index = this.at, count = this.junctions.length;
    if (index === 0) {
      this.grid = { half: this.half, count: Math.min(Math.max(Math.ceil(Math.sqrt(count)), 1), 512) };
      this.segmentCells = new Cells(this.grid.count ** 2);
      this.vertexCells = new Cells(this.grid.count ** 2);
      this.edgeCells = new Cells(this.grid.count ** 2);
      this.stamps = new Int32Array(count).fill(NONE);
    }
    if (index === count) {
      this.enter("route");
      return 1;
    }
    const segments = this.segments.data, at = index * 4, ax = segments[at]!, ay = segments[at + 1]!, bx = segments[at + 2]!, by = segments[at + 3]!;
    const first = this.vertex(ax, ay), second = this.vertex(bx, by);
    if (this.junctions.data[index]) this.ending.data[first] = this.ending.data[second] = 1;
    this.cover(ax, ay, bx, by);
    const { scratch, segmentCells, stamps } = this;
    const minX = Math.min(ax, bx), maxX = Math.max(ax, bx), minY = Math.min(ay, by), maxY = Math.max(ay, by);
    let work = scratch.length;
    for (let entry = 0; entry < scratch.length; entry++) {
      const cell = scratch.data[entry]!;
      for (let link = segmentCells.first(cell); link !== NONE; link = segmentCells.next(link)) {
        const other = segmentCells.item(link);
        work++;
        if (stamps[other] === index) continue;
        stamps[other] = index;
        const from = other * 4, cx = segments[from]!, cy = segments[from + 1]!, dx = segments[from + 2]!, dy = segments[from + 3]!;
        if (Math.max(cx, dx) < minX || Math.min(cx, dx) > maxX || Math.max(cy, dy) < minY || Math.min(cy, dy) > maxY) continue;
        const one = (dx - cx) * (ay - cy) - (dy - cy) * (ax - cx), two = (dx - cx) * (by - cy) - (dy - cy) * (bx - cx);
        if (Math.sign(one) * Math.sign(two) >= 0) continue;
        if (Math.sign((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)) * Math.sign((bx - ax) * (dy - ay) - (by - ay) * (dx - ax)) >= 0) continue;
        const sign = one > two ? 1 : -1;
        this.vertex(crossed(ax, bx, sign * one, sign * (one - two)), crossed(ay, by, sign * one, sign * (one - two)));
      }
      segmentCells.push(cell, index);
    }
    this.at++;
    return work;
  }

  private route(): number {
    const index = this.at;
    if (index === this.junctions.length) {
      this.gatherStars();
      this.enter("star");
      return this.edges.length;
    }
    const segments = this.segments.data, at = index * 4, ax = segments[at]!, ay = segments[at + 1]!, bx = segments[at + 2]!, by = segments[at + 3]!;
    this.cover(ax, ay, bx, by);
    const { scratch, vertexCells, touched, keys } = this;
    const xs = this.vertices.first.data, ys = this.vertices.second.data, ending = this.ending.data;
    const minX = Math.min(ax, bx) - 2, maxX = Math.max(ax, bx) + 2, minY = Math.min(ay, by) - 2, maxY = Math.max(ay, by) + 2;
    const towardX = Math.sign(bx - ax), towardY = Math.sign(by - ay);
    let work = scratch.length, count = 0;
    for (let entry = 0; entry < scratch.length; entry++) {
      for (let link = vertexCells.first(scratch.data[entry]!); link !== NONE; link = vertexCells.next(link)) {
        const id = vertexCells.item(link), x = xs[id]!, y = ys[id]!;
        work++;
        if (x < minX || x > maxX || y < minY || y > maxY) continue;
        if (!touches(ax, ay, bx, by, x, y) && !(ending[id] === 1 && grazes(ax, ay, bx, by, x, y))) continue;
        const key = towardX * x + towardY * y;
        let place = count++;
        for (; place > 0 && keys[place - 1]! > key; place--) {
          keys[place] = keys[place - 1]!;
          touched[place] = touched[place - 1]!;
        }
        keys[place] = key;
        touched[place] = id;
      }
    }
    for (let i = 1; i < count; i++) {
      const u = Math.min(touched[i - 1]!, touched[i]!), v = Math.max(touched[i - 1]!, touched[i]!);
      const id = this.edges.add(u, v);
      if (id >= 0) continue;
      this.cover(xs[u]!, ys[u]!, xs[v]!, ys[v]!);
      work += scratch.length;
      for (let entry = 0; entry < scratch.length; entry++) this.edgeCells.push(scratch.data[entry]!, ~id);
    }
    this.at++;
    return work;
  }

  /** ⭐️ Lists the outgoing half-edges of every vertex. */
  private gatherStars() {
    const count = this.edges.length, first = this.edges.first.data, second = this.edges.second.data;
    const starts = new Int32Array(this.vertices.length + 1), stars = new Int32Array(2 * count);
    for (let edge = 0; edge < count; edge++) {
      starts[first[edge]!]!++;
      starts[second[edge]!]!++;
    }
    for (let vertex = 0, total = 0; vertex < starts.length; vertex++) starts[vertex] = total += starts[vertex]!;
    for (let half = 2 * count - 1; half >= 0; half--) stars[--starts[half & 1 ? second[half >> 1]! : first[half >> 1]!]!] = half;
    this.starStarts = starts;
    this.stars = stars;
    this.nexts = new Int32Array(2 * count);
    this.cycleOf = new Int32Array(2 * count).fill(NONE);
  }

  private tail(half: number): number {
    return half & 1 ? this.edges.second.data[half >> 1]! : this.edges.first.data[half >> 1]!;
  }

  private x(half: number): number {
    return this.vertices.first.data[this.tail(half)]!;
  }

  private y(half: number): number {
    return this.vertices.second.data[this.tail(half)]!;
  }

  private star(): number {
    if (this.at === this.vertices.length) {
      this.enter("trace");
      return 1;
    }
    const { stars, nexts } = this, from = this.starStarts[this.at]!, to = this.starStarts[this.at + 1]!;
    if (to - from > 2) {
      const x = this.vertices.first.data[this.at]!, y = this.vertices.second.data[this.at]!;
      const before = (a: number, b: number) => {
        const ux = this.x(a ^ 1) - x, uy = this.y(a ^ 1) - y, vx = this.x(b ^ 1) - x, vy = this.y(b ^ 1) - y;
        const lower = Number(uy < 0 || (uy === 0 && ux < 0)) - Number(vy < 0 || (vy === 0 && vx < 0));
        return lower || compare(vx * uy, ux * vy);
      };
      if (to - from > 32) stars.subarray(from, to).sort(before);
      else {
        for (let at = from + 1; at < to; at++) {
          const half = stars[at]!;
          let place = at;
          for (; place > from && before(stars[place - 1]!, half) > 0; place--) stars[place] = stars[place - 1]!;
          stars[place] = half;
        }
      }
    }
    for (let at = from; at < to; at++) nexts[stars[at]! ^ 1] = stars[at === from ? to - 1 : at - 1]!;
    this.at++;
    return to - from + 1;
  }

  private trace(): number {
    const { cycleOf, nexts } = this;
    let half = this.walking;
    if (half === NONE) {
      if (this.at === cycleOf.length) {
        this.enter("nest");
        return 1;
      }
      if (cycleOf[this.at] !== NONE) {
        this.at++;
        return 1;
      }
      half = this.at;
      const id = this.starts.push(half);
      if (id === this.areas.length) {
        const larger = new Float64Array(2 * id);
        larger.set(this.areas);
        this.areas = larger;
      }
      this.areas[id] = 0;
      this.leftmost.push(this.tail(half));
      this.samples.push(NONE);
      this.parents.push(NONE);
      this.labelled.push(0);
    }
    const id = this.starts.length - 1, start = this.starts.data[id]!;
    const originX = this.x(start), originY = this.y(start), xs = this.vertices.first.data, ys = this.vertices.second.data;
    let area = this.areas[id]!, leftmost = this.leftmost.data[id]!, sample = this.samples.data[id]!, work = 1;
    for (; work <= STEP_WORK; work++) {
      cycleOf[half] = id;
      const from = this.tail(half), to = this.tail(half ^ 1);
      const ax = xs[from]!, ay = ys[from]!, bx = xs[to]!, by = ys[to]!;
      area += (ax - originX) * (by - originY) - (ay - originY) * (bx - originX);
      if (ay !== by && (sample === NONE || this.outranks(half, sample))) sample = half;
      if (ax < xs[leftmost]! || (ax === xs[leftmost] && ay < ys[leftmost]!)) leftmost = from;
      half = nexts[half]!;
      if (half === start) break;
    }
    this.areas[id] = area;
    this.leftmost.data[id] = leftmost;
    this.samples.data[id] = sample;
    if (half === start) {
      this.walking = NONE;
      this.at++;
      return work;
    }
    this.walking = half;
    return STEP_WORK;
  }

  private outranks(half: number, other: number): boolean {
    const ax = this.x(half), ay = this.y(half), bx = this.x(half ^ 1), by = this.y(half ^ 1), cx = this.x(other), cy = this.y(other), dx = this.x(other ^ 1), dy = this.y(other ^ 1);
    const length = (bx - ax) ** 2 + (by - ay) ** 2, rival = (dx - cx) ** 2 + (dy - cy) ** 2;
    return length > rival || (length === rival && (compare(ax, cx) || compare(ay, cy) || compare(bx, dx) || compare(by, dy)) < 0);
  }

  private nest(): number {
    const id = this.at;
    if (id === this.starts.length) {
      this.enter("index");
      return 1;
    }
    this.at++;
    if (this.areas[id]! > 0) return 1;
    const { edgeCells, grid } = this;
    const atX = this.vertices.first.data[this.leftmost.data[id]!]!, atY = this.vertices.second.data[this.leftmost.data[id]!]!;
    const row = column(grid, atY, 1) * grid.count;
    let best: { x: number; height: number; width: number; base: number; rise: number; half: number } | undefined;
    let work = 1;
    for (let cell = column(grid, atX, 0); cell >= 0; cell--) {
      for (let link = edgeCells.first(row + cell); link !== NONE; link = edgeCells.next(link)) {
        work++;
        let half = 2 * edgeCells.item(link);
        if (this.y(half) <= this.y(half ^ 1)) half ^= 1;
        const ax = this.x(half ^ 1), ay = this.y(half ^ 1), bx = this.x(half), by = this.y(half);
        if (ay > atY || by <= atY) continue;
        const width = bx - ax, height = by - ay, rise = atY - ay;
        if (rise * width >= (atX - ax) * height) continue;
        const x = ax + (rise * width) / height;
        let order = best ? compare(x, best.x) : 1;
        if (best && Math.abs(x - best.x) <= ROUNDING_MARGIN) {
          const exact = (BigInt(ax) * BigInt(height) + BigInt(rise) * BigInt(width)) * BigInt(best.height);
          const rival = (BigInt(best.base) * BigInt(best.height) + BigInt(best.rise) * BigInt(best.width)) * BigInt(height);
          order = exact > rival ? 1 : exact < rival ? -1 : compare(width * best.height, best.width * height);
        }
        if (order > 0) best = { x, height, width, base: ax, rise, half };
      }
      if (best && best.x >= low(grid, cell, 0)) break;
    }
    if (best) this.parents.data[id] = this.cycleOf[best.half]!;
    return work;
  }

  /** 🗂️ Lays out the surface grids once the arrangement is known. */
  private prepare(): number {
    if (this.rays === EMPTY) this.layRays();
    else if (this.opaque.prepare() && this.translucent.prepare()) this.enter("label");
    return STEP_WORK / 4;
  }

  private layRays() {
    const { edgeCells } = this, cells = this.grid.count ** 2;
    const first = this.edges.first.data, second = this.edges.second.data, xs = this.vertices.first.data, ys = this.vertices.second.data;
    const starts = new Int32Array(cells + 1), rays = new Int32Array(5 * edgeCells.length);
    let at = 0;
    for (let cell = 0; cell < cells; cell++) {
      for (let link = edgeCells.first(cell); link !== NONE; link = edgeCells.next(link)) {
        const edge = edgeCells.item(link), from = first[edge]!, to = second[edge]!;
        rays[at] = edge; rays[at + 1] = xs[from]!; rays[at + 2] = ys[from]!; rays[at + 3] = xs[to]!; rays[at + 4] = ys[to]!;
        at += 5;
      }
      starts[cell + 1] = at;
    }
    this.rayStarts = starts;
    this.rays = rays;
  }

  /** 🪆️ The outer cycle of the face a cycle belongs to, or none outside the drawing. */
  private face(cycle: number): number {
    const { areas } = this, parents = this.parents.data;
    let root = cycle;
    while (root !== NONE && areas[root]! <= 0) root = parents[root]!;
    for (let at = cycle; at !== NONE && areas[at]! <= 0; ) {
      const up = parents[at]!;
      parents[at] = root;
      at = up;
    }
    return root;
  }

  private label(): number {
    const id = this.at;
    if (id === this.starts.length) {
      this.degrees = new Int32Array(this.vertices.length);
      this.around = new Int32Array(2 * this.vertices.length);
      const labelled = this.labelled.data;
      for (let cycle = 0; cycle < id; cycle++) {
        const face = this.face(cycle);
        if (face !== cycle) labelled[cycle] = face === NONE ? 0 : labelled[face]!;
      }
      this.enter("keep");
      return 1;
    }
    if (id === 0) this.findHoles();
    this.at++;
    if (this.areas[id]! <= 0) return 1;
    const sample = this.samples.data[id]!;
    const middleX = (this.x(sample) + this.x(sample ^ 1)) * 0.5, middleY = (this.y(sample) + this.y(sample ^ 1)) * 0.5;
    const side = this.y(sample ^ 1) > this.y(sample) ? -1 : 1;
    let nearest = this.holed[id] ? Infinity : this.across(id, sample, middleX, middleY, side), work = 8;
    if (nearest === Infinity) nearest = this.cast(sample, middleX, middleY, side);
    else work += RAY_BORDER;
    if (Number.isFinite(nearest)) work += this.paint(id, middleX + side * nearest * 0.5, middleY);
    return work;
  }

  private findHoles() {
    const count = this.starts.length;
    this.holed = new Uint8Array(count);
    for (let cycle = 0; cycle < count; cycle++) {
      if (this.areas[cycle]! > 0) continue;
      const face = this.face(cycle);
      if (face !== NONE) this.holed[face] = 1;
    }
  }

  /** 📐️ The distance from a point of the sample edge to the nearest edge of a short border without holes; a ray inside such a face meets no other edge first. */
  private across(cycle: number, sample: number, middleX: number, middleY: number, side: number): number {
    const { nexts } = this, first = this.edges.first.data, second = this.edges.second.data, xs = this.vertices.first.data, ys = this.vertices.second.data;
    const start = this.starts.data[cycle]!;
    let nearest = Infinity, half = start;
    for (let count = 0; count < RAY_BORDER; count++) {
      const edge = half >> 1;
      if (edge !== sample >> 1) {
        const from = first[edge]!, to = second[edge]!, cy = ys[from]!, dy = ys[to]!;
        if (!((middleY < cy && middleY < dy) || (middleY > cy && middleY > dy))) {
          const cx = xs[from]!, dx = xs[to]!;
          const distance = side * ((cy === dy ? cx : cx + ((middleY - cy) * (dx - cx)) / (dy - cy)) - middleX);
          if (distance > 1e-8 && distance < nearest) nearest = distance;
          const further = side * (dx - middleX);
          if (cy === dy && further > 1e-8 && further < nearest) nearest = further;
        }
      }
      half = nexts[half]!;
      if (half === start) return nearest;
    }
    return Infinity;
  }

  /** 🔦️ The same distance to any edge, cell by cell along the row. */
  private cast(sample: number, middleX: number, middleY: number, side: number): number {
    const { rayStarts, rays, grid } = this, skipped = sample >> 1;
    const row = column(grid, middleY, 1) * grid.count;
    let nearest = Infinity;
    for (let cell = column(grid, middleX, 0); ; cell += side) {
      for (let at = rayStarts[row + cell]!, end = rayStarts[row + cell + 1]!; at < end; at += 5) {
        if (rays[at] === skipped) continue;
        const cy = rays[at + 2]!, dy = rays[at + 4]!;
        if ((middleY < cy && middleY < dy) || (middleY > cy && middleY > dy)) continue;
        const cx = rays[at + 1]!, dx = rays[at + 3]!;
        const distance = side * ((cy === dy ? cx : cx + ((middleY - cy) * (dx - cx)) / (dy - cy)) - middleX);
        if (distance > 1e-8 && distance < nearest) nearest = distance;
        const further = side * (dx - middleX);
        if (cy === dy && further > 1e-8 && further < nearest) nearest = further;
      }
      const reached = side > 0 ? low(grid, cell + 1, 0) - middleX : middleX - low(grid, cell, 0);
      if (nearest <= reached || (side > 0 && cell + 1 === grid.count) || (side < 0 && cell === 0)) return nearest;
    }
  }

  /** 🎨️ Labels a face with what is seen at one point of it: the front opaque paint and the sheets before it. */
  private paint(cycle: number, x: number, y: number): number {
    const { opaque: solids, translucent } = this;
    const range = Math.max(solids.farthest, translucent.farthest) - Math.min(solids.nearest, translucent.nearest);
    const tolerance = Math.max(range * DEPTH_TOLERANCE, 1e-12);
    let work = solids.collect(this.half, x, y, tolerance, Infinity, true);
    let nearest = Infinity, opaque = NONE, first = Infinity;
    for (let hit = 0; hit < solids.found; hit++) nearest = Math.min(nearest, solids.hitDepths[hit]!);
    const limit = nearest + tolerance;
    for (let hit = 0; hit < solids.found; hit++) {
      if (solids.hitDepths[hit]! > limit || solids.hitOrders[hit]! >= first) continue;
      opaque = solids.hitPaints[hit]!;
      first = solids.hitOrders[hit]!;
    }
    const sheets: [number, number, number][] = [];
    if (translucent.count > 0) {
      work += translucent.collect(this.half, x, y, tolerance, opaque === NONE ? Infinity : limit, false);
      for (let hit = 0; hit < translucent.found; hit++) {
        const depth = translucent.hitDepths[hit]!, order = translucent.hitOrders[hit]!;
        if (opaque === NONE || depth < nearest - tolerance || (depth <= limit && order < first)) sheets.push([depth, translucent.hitPaints[hit]!, order]);
      }
    }
    if (sheets.length === 0) {
      let id = this.plainLabels.get(opaque);
      if (id === undefined) this.plainLabels.set(opaque, (id = this.labels.push({ opaque, sheets: [] }) - 1));
      this.labelled.data[cycle] = id;
      return work;
    }
    sheets.sort((a, b) => a[1] - b[1] || a[0] - b[0] || a[2] - b[2]);
    const distinct: [number, number, number][] = [];
    for (const sheet of sheets) {
      const last = distinct[distinct.length - 1];
      if (!last || last[1] !== sheet[1] || sheet[0] - last[0] > tolerance) distinct.push(sheet);
      else last[2] = Math.min(last[2], sheet[2]);
    }
    distinct.sort((a, b) => b[0] - a[0]);
    for (let start = 0, end = 1; end <= distinct.length; end++) {
      if (end < distinct.length && distinct[end - 1]![0] - distinct[end]![0] <= tolerance) continue;
      distinct.splice(start, end - start, ...distinct.slice(start, end).sort((a, b) => b[2] - a[2]));
      start = end;
    }
    const label = { opaque, sheets: distinct.map((sheet) => sheet[1]) }, key = `${opaque}:${label.sheets.join(",")}`;
    let id = this.sheetLabels.get(key);
    if (id === undefined) this.sheetLabels.set(key, (id = this.labels.push(label) - 1));
    this.labelled.data[cycle] = id;
    return work;
  }

  private keep(): number {
    const { cycleOf, degrees, around } = this, labelled = this.labelled.data, count = this.edges.length;
    const stop = Math.min(count, this.at + STEP_WORK / 4);
    for (let index = this.at; index < stop; index++) {
      if (labelled[cycleOf[2 * index]!] === labelled[cycleOf[2 * index + 1]!]) continue;
      const u = this.edges.first.data[index]!, v = this.edges.second.data[index]!;
      if (degrees[u]! < 2) around[2 * u + degrees[u]!] = v;
      if (degrees[v]! < 2) around[2 * v + degrees[v]!] = u;
      degrees[u]!++;
      degrees[v]!++;
    }
    this.at = stop;
    if (stop === count) {
      this.layers = 1 + this.labels.reduce((most, label) => Math.max(most, label.sheets.length), 0);
      this.seen = new Int32Array(this.vertices.length);
      this.startLayer(0);
    }
    return STEP_WORK / 4;
  }

  private startLayer(layer: number) {
    this.layer = layer;
    const cycles = this.starts.length, labelled = this.labelled.data;
    const paints = Int32Array.from(this.labels, ({ opaque, sheets }) => (layer === 0 ? opaque : (sheets[layer - 1] ?? NONE)));
    this.components = new Int32Array(cycles);
    this.painted = new Int32Array(cycles);
    for (let cycle = 0; cycle < cycles; cycle++) {
      this.components[cycle] = cycle;
      this.painted[cycle] = paints[labelled[cycle]!]!;
    }
    this.visited = new Uint8Array(2 * this.edges.length);
    this.enter("join");
  }

  private root(face: number): number {
    const { components } = this;
    while (components[face] !== face) face = components[face] = components[components[face]!]!;
    return face;
  }

  private join(): number {
    const { cycleOf, painted } = this, count = this.edges.length;
    const stop = Math.min(count, this.at + STEP_WORK / 4);
    for (let index = this.at; index < stop; index++) {
      const left = cycleOf[2 * index]!, right = cycleOf[2 * index + 1]!;
      if (left === right || painted[left] === NONE || painted[left] !== painted[right]) continue;
      const a = this.root(this.face(left)), b = this.root(this.face(right));
      this.components[Math.max(a, b)] = Math.min(a, b);
    }
    this.at = stop;
    if (stop === count) this.enter("outline");
    return STEP_WORK / 4;
  }

  private outline(): number {
    const { cycleOf, painted, visited, nexts, seen, touched: stack } = this;
    const index = this.at;
    if (index === visited.length) {
      this.pending = [...this.loops];
      this.loops.clear();
      this.enter("publish");
      return 1;
    }
    this.at++;
    const cycle = cycleOf[index]!, paint = painted[cycle]!;
    if (visited[index] || paint === NONE || painted[cycleOf[index ^ 1]!] === paint) return 1;
    const component = this.root(this.face(cycle));
    let half = index, work = 1, depth = 0;
    for (;;) {
      const vertex = this.tail(half), known = seen[vertex]!;
      if (known > 0) {
        this.closeLoop(component, stack, known - 1, depth);
        while (depth > known) seen[stack[--depth]!] = 0;
      } else {
        stack[depth++] = vertex;
        seen[vertex] = depth;
      }
      if (half === index && visited[half]) break;
      visited[half] = 1;
      let next = nexts[half]!;
      while (painted[cycleOf[next ^ 1]!] === paint) {
        next = nexts[next ^ 1]!;
        work++;
      }
      half = next;
      work++;
    }
    while (depth > 0) seen[stack[--depth]!] = 0;
    return work;
  }

  private nextLayer() {
    if (this.layer + 1 < this.layers) this.startLayer(this.layer + 1);
    else this.enter("emit");
  }

  /** 🤝️ Notes the colour ranges on both sides of one common border; the earlier one owns the seam. */
  private adjoin(): number {
    const { cycleOf, painted } = this, { paints, acrossTargets } = this.backed!;
    if (this.at === 0) {
      const cycles = this.starts.length;
      this.regionOf = new Int32Array(cycles).fill(NONE);
      this.rangeOf = new Int32Array(cycles).fill(NONE);
      const ranges = paints.map((paint) => (paint ? bucket(paint) : NONE));
      for (let cycle = 0; cycle < cycles; cycle++) {
        if (painted[cycle] === NONE) continue;
        this.regionOf[cycle] = this.root(this.face(cycle));
        this.rangeOf[cycle] = ranges[painted[cycle]!] ?? NONE;
      }
    }
    const { regionOf, rangeOf } = this;
    const stop = Math.min(this.edges.length, this.at + STEP_WORK / 8);
    for (let index = this.at; index < stop; index++) {
      const left = cycleOf[2 * index]!, right = cycleOf[2 * index + 1]!;
      if (painted[left] === painted[right]) continue;
      const one = paints[painted[left]!], two = paints[painted[right]!];
      if (one) this.borders.push(2 * index);
      if (two) this.borders.push(2 * index + 1);
      if (!one || !two || !(acrossTargets || one.target === two.target)) continue;
      const key = Math.min(rangeOf[left]!, rangeOf[right]!);
      let seam = this.seams.get(key);
      if (!seam) this.seams.set(key, (seam = { low: [255, 255, 255], high: [0, 0, 0], neighbours: new Set() }));
      seam.neighbours.add(regionOf[left]!).add(regionOf[right]!);
      for (let side = 0; side < 2; side++) {
        if (rangeOf[side ? right : left] !== key) continue;
        const color = (side ? two : one).color;
        for (let channel = 0; channel < 3; channel++) {
          const value = (color >> (16 - 8 * channel)) & 255;
          if (value < seam.low[channel]!) seam.low[channel] = value;
          if (value > seam.high[channel]!) seam.high[channel] = value;
        }
      }
    }
    this.at = stop;
    if (stop === this.edges.length) this.startRims();
    return STEP_WORK / 4;
  }

  /** 🧮️ Groups the borders by region and counts for every colour range the borders of what is painted from it on. */
  private startRims() {
    const { cycleOf, regionOf, rangeOf } = this, count = this.borders.length, borders = this.borders.data, across = this.backed!.acrossTargets;
    this.rimKeys = [...this.seams.keys()].sort((a, b) => a - b);
    this.rimIndex = 0;
    this.rimStage = "gauge";
    const { rimKeys } = this;
    this.borderStarts = new Int32Array(this.starts.length + 1);
    this.bordersOf = new Int32Array(count);
    this.suffixSizes = new Int32Array(rimKeys.length + 1);
    const rank = (range: number) => {
      let from = 0, to = rimKeys.length;
      while (from < to) {
        const middle = (from + to) >> 1;
        if (rimKeys[middle]! <= range) from = middle + 1;
        else to = middle;
      }
      return from;
    };
    const ranks = new Int32Array(this.starts.length).fill(NONE);
    const ranked = (cycle: number) => (ranks[cycle] === NONE ? (ranks[cycle] = rank(rangeOf[cycle]!)) : ranks[cycle]!);
    let layer = NONE, floor = 0;
    for (let at = 0; at < count; at++) {
      const cycle = cycleOf[borders[at]!]!, beside = cycleOf[borders[at]! ^ 1]!, own = rangeOf[cycle]!, other = rangeOf[beside]!;
      this.borderStarts[regionOf[cycle]!]!++;
      const target = Math.floor(own / BUCKETS);
      if (!across && target !== layer) floor = rank((layer = target) * BUCKETS - 1);
      const from = Math.max(floor, other !== NONE && (across || Math.floor(other / BUCKETS) === target) ? ranked(beside) : 0), to = ranked(cycle);
      if (from >= to) continue;
      this.suffixSizes[from]!++;
      this.suffixSizes[to]!--;
    }
    for (let at = 1; at < this.suffixSizes.length; at++) this.suffixSizes[at]! += this.suffixSizes[at - 1]!;
    for (let region = 0, total = 0; region < this.borderStarts.length; region++) this.borderStarts[region] = total += this.borderStarts[region]!;
    for (let at = count - 1; at >= 0; at--) this.bordersOf[--this.borderStarts[regionOf[cycleOf[borders[at]!]!]!]!] = borders[at]!;
    this.members = new Int32Array(this.starts.length).fill(NONE);
    this.walked = new Int32Array(2 * this.edges.length).fill(NONE);
    this.enter("rim");
  }

  /**
   * 🔎️ Whether the region beside a half-edge belongs to the present backing. It is made of either the regions on the
   * seams of its colour range or of everything painted from that range on in its layer.
   */
  private backs(half: number, key: number): boolean {
    const cycle = this.cycleOf[half]!;
    if (!this.rimSuffix) return this.regionOf[cycle] !== NONE && this.members[this.regionOf[cycle]!] === this.rimIndex;
    const range = this.rangeOf[cycle]!;
    return range >= key && (this.backed!.acrossTargets || Math.floor(range / BUCKETS) === Math.floor(key / BUCKETS));
  }

  /** ⭕️ Measures both shapes of one backing and walks the border of the smaller; inner borders are never visited. */
  private rim(): number {
    const key = this.rimKeys[this.rimIndex];
    if (key === undefined) {
      this.borders.release();
      this.nextLayer();
      return 1;
    }
    if (this.rimHalf !== NONE) return this.walk(key);
    const { walked, borderStarts, bordersOf } = this;
    if (this.rimStage === "gauge") {
      const { neighbours } = this.seams.get(key)!;
      for (const region of neighbours) this.members[region] = this.rimIndex;
      this.rimSuffix = false;
      const own: number[] = [];
      let size = 0, work = 1;
      for (const region of neighbours) {
        for (let at = borderStarts[region]!, end = borderStarts[region + 1]!; at < end; at++) {
          work++;
          if (this.backs(bordersOf[at]! ^ 1, key)) continue;
          if (size++ < GATHERED) own.push(bordersOf[at]!);
        }
      }
      this.rimSuffix = this.suffixSizes[this.rimIndex]! < size;
      this.rimAt = 0;
      if (this.rimSuffix || size > GATHERED) this.rimStage = "scan";
      else {
        this.rimStarts = Int32Array.from(own).sort();
        this.rimStage = "gather";
      }
      return work;
    }
    const scanned = this.rimStage === "scan", list = scanned ? this.borders.data : this.rimStarts, length = scanned ? this.borders.length : list.length;
    for (let work = 1; this.rimAt < length; work++) {
      if (work > STEP_WORK) return work;
      const start = list[this.rimAt++]!;
      if (walked[start] === this.rimIndex || (scanned && (!this.backs(start, key) || this.backs(start ^ 1, key)))) continue;
      this.rimHalf = start;
      return work;
    }
    const { low, high } = this.seams.get(key)!;
    const color = low.reduce((value, channel, index) => value * 256 + ((channel + high[index]!) >> 1), 0);
    const loops = this.rimLoops.sort(compareLoop).map(pixels);
    this.backings.push({ target: Math.floor(key / BUCKETS), color, loops });
    this.rimLoops = [];
    this.rimIndex++;
    this.rimStage = "gauge";
    return loops.length + 1;
  }

  private walk(key: number): number {
    const { nexts, walked } = this, xs = this.vertices.first.data, ys = this.vertices.second.data;
    let half = this.rimHalf, work = 0;
    while (work < STEP_WORK) {
      if (walked[half] === this.rimIndex) return work + this.closeRim();
      walked[half] = this.rimIndex;
      const vertex = this.tail(half);
      this.rimPoints.push(xs[vertex]!, ys[vertex]!);
      let next = nexts[half]!;
      while (this.backs(next ^ 1, key)) {
        next = nexts[next ^ 1]!;
        work += RIM_WORK;
      }
      half = next;
      work += RIM_WORK;
    }
    this.rimHalf = half;
    return work;
  }

  private closeRim(): number {
    const points = this.rimPoints, length = points.length;
    this.rimPoints = [];
    this.rimHalf = NONE;
    const corners: Loop = [];
    for (let at = 0; at < length; at += 2) {
      const before = at === 0 ? length - 2 : at - 2, after = at + 2 === length ? 0 : at + 2, x = points[at]!, y = points[at + 1]!;
      if ((x - points[before]!) * (points[after + 1]! - y) !== (y - points[before + 1]!) * (points[after]! - x)) corners.push(x, y);
    }
    if (corners.length >= 6) this.rimLoops.push(rotated(corners));
    return length;
  }

  /** ➰️ Keeps the corners of one simple loop of the walked vertices. */
  private closeLoop(component: number, vertices: number[], from: number, to: number) {
    const xs = this.vertices.first.data, ys = this.vertices.second.data, { degrees, around } = this;
    const loop: Loop = [];
    for (let at = from; at < to; at++) {
      const vertex = vertices[at]!, x = xs[vertex]!, y = ys[vertex]!;
      if (degrees[vertex] === 2) {
        const a = around[2 * vertex]!, b = around[2 * vertex + 1]!;
        if ((xs[a]! - x) * (ys[b]! - y) === (ys[a]! - y) * (xs[b]! - x)) continue;
      }
      loop.push(x, y);
    }
    if (loop.length < 6) return;
    const loops = this.loops.get(component);
    if (loops) loops.push(rotated(loop));
    else this.loops.set(component, [rotated(loop)]);
  }

  private publish(): number {
    const next = this.pending.pop();
    if (!next) {
      if (this.layer === 0 && this.backed) this.enter("adjoin");
      else this.nextLayer();
      return 1;
    }
    const [component, found] = next;
    const loops = found.length === 1 ? found : found
      .map((loop) => ({ loop, hole: Number(loopArea(loop) < 0) }))
      .sort((a, b) => a.hole - b.hole || compareLoop(a.loop, b.loop))
      .map((entry) => entry.loop);
    const heap = this.regions;
    const region = { layer: this.layer, paint: this.painted[component]!, loops };
    let at = heap.length;
    for (let parent = (at - 1) >> 1; at > 0 && compareRegions(region, heap[parent]!) < 0; parent = (at - 1) >> 1) {
      heap[at] = heap[parent]!;
      at = parent;
    }
    heap[at] = region;
    return loops.reduce((work, loop) => work + loop.length / 2, REGION_WORK);
  }

  /** 📤️ Hands the regions over one by one, smallest first. */
  private emit(): number {
    const heap = this.regions;
    const first = heap[0];
    if (!first) {
      this.enter("done");
      return 1;
    }
    const last = heap.pop()!;
    if (heap.length > 0) {
      let at = 0;
      for (let child = 1; child < heap.length; child = 2 * at + 1) {
        if (child + 1 < heap.length && compareRegions(heap[child + 1]!, heap[child]!) < 0) child++;
        if (compareRegions(heap[child]!, last) >= 0) break;
        heap[at] = heap[child]!;
        at = child;
      }
      heap[at] = last;
    }
    this.emitted.push({ layer: first.layer, paint: first.paint, loops: first.loops.map(pixels) });
    return first.loops.reduce((work, loop) => work + loop.length / 2, REGION_WORK);
  }

  private finish(): RegionStep {
    const { emitted: regions, backings } = this;
    this.emitted = [];
    this.backings = [];
    return { state: "finished", regions, backings };
  }

  /** 🧹️ Releases retained geometry in bounded parts, also after cancellation. */
  closeStep(): boolean {
    this.phase = "done";
    for (const surfaces of [this.opaque, this.translucent]) {
      if (surfaces.count === 0) continue;
      surfaces.release();
      return false;
    }
    for (const list of [this.pending, this.regions, this.emitted, this.rimLoops, this.backings] as unknown[][]) {
      if (list.length === 0) continue;
      list.length = Math.max(0, list.length - STEP_WORK);
      return false;
    }
    if (this.segments.length > 0) {
      for (const list of [this.segments, this.junctions, this.vertices, this.edges, this.ending, this.scratch, this.starts, this.leftmost, this.samples, this.parents, this.labelled, this.borders]) list.release();
      this.segmentCells = this.vertexCells = this.edgeCells = new Cells(0);
      this.stamps = this.starStarts = this.stars = this.nexts = this.cycleOf = this.degrees = this.around = this.components = this.painted = this.seen = EMPTY;
      this.regionOf = this.rangeOf = this.borderStarts = this.bordersOf = this.suffixSizes = this.members = this.walked = this.rimStarts = EMPTY;
      this.rayStarts = this.rays = EMPTY;
      this.holed = new Uint8Array(0);
      this.areas = new Float64Array(0);
      this.visited = new Uint8Array(0);
      return false;
    }
    this.labels = [];
    this.touched = [];
    this.keys = [];
    this.rimPoints = [];
    this.rimKeys = [];
    this.plainLabels.clear();
    this.sheetLabels.clear();
    this.loops.clear();
    this.seams.clear();
    return true;
  }

  isEmpty(): boolean {
    return this.segments.length === 0 && this.opaque.count === 0 && this.translucent.count === 0 && this.regions.length === 0;
  }
}
