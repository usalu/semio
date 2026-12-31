/** 📐️ Clips projected mesh edges and classifies their spans against opaque faces. */

export type ClipPoint = readonly [number, number, number, number];
export type Point = readonly [number, number, number];
export type Edge = readonly [Point, Point];
type Triangle = readonly [Point, Point, Point];
type Interval = [number, number];
export type Span = { range: Interval; hidden: boolean };

/** 📏️ Relative depth gap below which a line lies on a face: model vertices carry `f32` precision, so coplanar sources differ by that much. */
const DEPTH_TOLERANCE = 2 ** -28;
const PARAMETER_TOLERANCE = 1e-12;
const FINEST_LEVEL = 9;
const FINEST_CELL = 2;
const CELL_PADDING = 1e-7;
const FACES_PER_STEP = 1024;
const OUTLINE_OFFSET = 0.25;
const OUTLINE_MINIMUM = 2;
const FAR_DEPTH = 1;

function planeDistance(point: ClipPoint, plane: number): number {
  return point[3] + (plane % 2 === 0 ? 1 : -1) * point[Math.floor(plane / 2)]!;
}

function interpolate(a: ClipPoint, b: ClipPoint, t: number): ClipPoint {
  return [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2]), a[3] + t * (b[3] - a[3])];
}

export function clipEdge([a, b]: readonly [ClipPoint, ClipPoint]): [ClipPoint, ClipPoint] | undefined {
  for (let plane = 0; plane < 6; plane++) {
    const da = planeDistance(a, plane), db = planeDistance(b, plane);
    if (da < 0 && db < 0) return undefined;
    if (da < 0) a = interpolate(a, b, da / (da - db));
    else if (db < 0) b = interpolate(a, b, da / (da - db));
  }
  return [a, b];
}

export function clipTriangle(points: readonly [ClipPoint, ClipPoint, ClipPoint]): ClipPoint[] {
  return clipPolygon(points, 0);
}

/** ✂️ Clips a closed contour against the camera's near and far planes. */
export function clipDepthPolygon(points: readonly ClipPoint[]): ClipPoint[] {
  return clipPolygon(points, 4);
}

function clipPolygon(points: readonly ClipPoint[], firstPlane: number): ClipPoint[] {
  let polygon = [...points];
  for (let plane = firstPlane; plane < 6 && polygon.length > 0; plane++) {
    const output: ClipPoint[] = [];
    for (let index = 0; index < polygon.length; index++) {
      const a = polygon[index]!, b = polygon[(index + 1) % polygon.length]!;
      const da = planeDistance(a, plane), db = planeDistance(b, plane);
      if (da >= 0) output.push(a);
      if ((da < 0 && db > 0) || (da > 0 && db < 0)) output.push(interpolate(a, b, da / (da - db)));
    }
    polygon = output;
  }
  return polygon;
}

export function projectPoint(point: ClipPoint, width: number, height: number): Point {
  return [(point[0] / point[3]) * width * 0.5, (-point[1] / point[3]) * height * 0.5, point[2] / point[3]];
}

export function signedArea(a: Point, b: Point, point: Point): number {
  return (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]);
}

function intersectPositive(interval: Interval, a: number, b: number): boolean {
  if (a < 0 && b < 0) return false;
  if (a < 0) interval[0] = Math.max(interval[0], a / (a - b));
  if (b < 0) interval[1] = Math.min(interval[1], a / (a - b));
  return interval[1] - interval[0] > PARAMETER_TOLERANCE;
}

const STRIDE = 16;
const DEPTH_BUCKETS = 1024;
const INDEX_PER_STEP = 4096;
/** 🧮️ Cells a face may take at its level: long thin faces then lie in small cells along their length instead of a few large ones. */
const FACE_CELLS = 16;
/** 🛋️ Cells to make room for per expected face. */
const CELL_ROOM = 8;
/** 🎭️ Faces remembered from the last hidden edge. */
const VEIL_FACES = 8;

/** 🗂️ One resolution of the screen grid: per cell a run of occluder references ordered by the depth bucket of their faces, the depth no face undercuts inside the cell, and the nearest of these depths. */
interface Level {
  readonly start: Int32Array;
  readonly items: Int32Array;
  readonly depths: Float32Array;
  readonly near: Float64Array;
}

/** 🧾️ The finished grids and the depth range one bucket spans. */
interface Index {
  readonly levels: (Level | undefined)[];
  readonly bucket: number;
}

/** 🪜️ Share by which a stored depth bound stays below the computed one, above the rounding of single precision. */
const DEPTH_SLACK = 2 ** -22;

/** 🙈️ Whether one covered run holds the whole range. */
function hides(covered: readonly number[], enter: number, leave: number): boolean {
  for (let at = 0; at < covered.length && covered[at]! <= enter; at += 2) if (covered[at + 1]! >= leave) return true;
  return false;
}

/** 🌑️ Whether the whole edge is covered. */
function full(covered: readonly number[]): boolean {
  return covered.length === 2 && covered[0] === 0 && covered[1] === 1;
}

function grown<T extends Float64Array | Float32Array | Int32Array>(source: T): T {
  const larger = new (source.constructor as new (length: number) => T)(source.length * 2);
  larger.set(source);
  return larger;
}

/** 🗺️ Occluding faces in a hierarchy of screen grids; a face is referenced from the few cells its outline covers on the finest level that holds it so. */
export class Occluders {
  private faces: Float64Array;
  /** 📍️ Level of each face and the end of its run in `cells`. */
  private places: Int32Array;
  private cells: Int32Array;
  private depths: Float32Array;
  private used = 0;
  private count = 0;
  private nearest = Infinity;
  private farthest = -Infinity;
  private index: Index | undefined;
  /** 🫥️ The faces that together hid the last hidden edge; its neighbours mostly hide behind the same ones. */
  private veil: number[] = [];
  private found: number[] = [];
  private stamps = new Int32Array(0);
  private stamp = 0;
  /** 🔖️ The edge in work, the runs covered so far and where its search goes on. */
  private edge!: Edge;
  private readonly covered: number[] = [];
  private atLevel = 0;
  private atColumn = -1;
  private atRow = -1;
  private atItem = -1;
  private readonly finest: number;
  private readonly minimum: readonly [number, number];
  private readonly scale: readonly [number, number];

  /** 📏️ `expected` is the number of faces to make room for at once. */
  constructor(width: number, height: number, expected = 64) {
    const room = Math.max(64, expected);
    this.faces = new Float64Array(room * STRIDE);
    this.places = new Int32Array(room * 2);
    this.cells = new Int32Array(room * CELL_ROOM);
    this.depths = new Float32Array(room * CELL_ROOM);
    const columns = Math.max(width, 1), rows = Math.max(height, 1);
    this.finest = Math.min(FINEST_LEVEL, Math.max(1, Math.floor(Math.log2(Math.max(columns, rows) / FINEST_CELL))));
    this.minimum = [columns * -0.5, rows * -0.5];
    this.scale = [(1 << this.finest) / columns, (1 << this.finest) / rows];
  }

  private unit(value: number, axis: 0 | 1): number {
    return (value - this.minimum[axis]) * this.scale[axis];
  }

  private cell(value: number, level: number): number {
    return Math.min((1 << level) - 1, Math.max(0, Math.floor(value)));
  }

  add([a, b, c]: Triangle) {
    this.addCorners(a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]);
  }

  /** 🔺️ Adds an opaque triangle by its nine coordinates. */
  addCorners(ax: number, ay: number, az: number, bx: number, by: number, bz: number, cx: number, cy: number, cz: number) {
    const area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if (!Number.isFinite(area) || area === 0) return;
    const minX = Math.min(ax, bx, cx), minY = Math.min(ay, by, cy), maxX = Math.max(ax, bx, cx), maxY = Math.max(ay, by, cy);
    const near = Math.min(az, bz, cz);
    const extent = Math.max(maxX - minX, maxY - minY);
    const magnitude = Math.max(extent, Math.abs(minX), Math.abs(minY), Math.abs(maxX), Math.abs(maxY));
    const conditioning = ((Math.max(az, bz, cz) - near) * extent * magnitude) / Math.abs(area);
    if (!Number.isFinite(conditioning)) return;
    const { faces: known, count } = this;
    if (count * STRIDE === known.length) {
      this.faces = grown(known);
      this.places = grown(this.places);
    }
    const { faces } = this, at = count * STRIDE;
    faces[at] = ax; faces[at + 1] = ay; faces[at + 2] = az;
    faces[at + 3] = bx; faces[at + 4] = by; faces[at + 5] = bz;
    faces[at + 6] = cx; faces[at + 7] = cy; faces[at + 8] = cz;
    faces[at + 9] = area; faces[at + 10] = near; faces[at + 11] = conditioning;
    faces[at + 12] = minX; faces[at + 13] = minY; faces[at + 14] = maxX; faces[at + 15] = maxY;
    const spread = (maxX - minX) * this.scale[0] + (maxY - minY) * this.scale[1], covered = Math.abs(area) * 0.5 * this.scale[0] * this.scale[1];
    let shift = 0;
    while (shift < this.finest && (covered / (1 << shift) + spread) / (1 << shift) + 1 > FACE_CELLS) shift++;
    this.places[count * 2] = this.finest - shift;
    this.lay(at, shift);
    this.places[count * 2 + 1] = this.used;
    this.nearest = Math.min(this.nearest, near);
    this.farthest = Math.max(this.farthest, near);
    this.count++;
    this.index = undefined;
  }

  /** 🧇️ Lists the cells that the face at an offset covers, column by column. */
  private lay(at: number, shift: number): void {
    const { faces } = this, level = this.finest - shift, shrink = 1 << shift, last = (1 << level) - 1;
    const ax = this.unit(faces[at]!, 0) / shrink, ay = this.unit(faces[at + 1]!, 1) / shrink, bx = this.unit(faces[at + 3]!, 0) / shrink, by = this.unit(faces[at + 4]!, 1) / shrink, cx = this.unit(faces[at + 6]!, 0) / shrink, cy = this.unit(faces[at + 7]!, 1) / shrink;
    const left = this.cell(Math.min(ax, bx, cx) - CELL_PADDING, level), right = this.cell(Math.max(ax, bx, cx) + CELL_PADDING, level);
    const az = faces[at + 2]!, near = faces[at + 10]!, slack = DEPTH_SLACK * (1 + faces[at + 11]!);
    const turn = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax), bz = faces[at + 5]! - az, cz = faces[at + 8]! - az;
    const slopeX = (bz * (cy - ay) - cz * (by - ay)) / turn, slopeY = (cz * (bx - ax) - bz * (cx - ax)) / turn;
    const offsetX = slopeX < 0 ? 1 + CELL_PADDING : -CELL_PADDING, offsetY = slopeY < 0 ? 1 + CELL_PADDING : -CELL_PADDING;
    for (let column = left; column <= right; column++) {
      const low = column === 0 ? -Infinity : column - CELL_PADDING, high = column === last ? Infinity : column + 1 + CELL_PADDING;
      let from = Infinity, to = -Infinity;
      for (let side = 0; side < 3; side++) {
        const px = side === 0 ? ax : side === 1 ? bx : cx, py = side === 0 ? ay : side === 1 ? by : cy, qx = side === 0 ? bx : side === 1 ? cx : ax, qy = side === 0 ? by : side === 1 ? cy : ay;
        if (Math.max(px, qx) < low || Math.min(px, qx) > high) continue;
        const run = qx - px;
        let start = py, end = qy;
        if (Math.abs(run) > CELL_PADDING) {
          start = py + Math.min(1, Math.max(0, (Math.max(low, Math.min(px, qx)) - px) / run)) * (qy - py);
          end = py + Math.min(1, Math.max(0, (Math.min(high, Math.max(px, qx)) - px) / run)) * (qy - py);
        }
        from = Math.min(from, start, end);
        to = Math.max(to, start, end);
      }
      if (from > to) continue;
      const bottom = this.cell(to + CELL_PADDING, level);
      for (let row = this.cell(from - CELL_PADDING, level); row <= bottom; row++) {
        if (this.used === this.cells.length) {
          this.cells = grown(this.cells);
          this.depths = grown(this.depths);
        }
        const inner = column > 0 && column < last && row > 0 && row < last, bound = inner ? az + slopeX * (column + offsetX - ax) + slopeY * (row + offsetY - ay) : near;
        this.depths[this.used] = (bound > near ? bound : near) - slack;
        this.cells[this.used++] = (row << level) + column;
      }
    }
  }

  /** 🏗️ Orders the faces by depth bucket and lays the cell runs out in flat arrays, yielding between chunks. */
  *prepare(): Generator<void, void> {
    if (this.index) return;
    const { count, places, faces, cells, depths } = this;
    const width = (this.farthest - this.nearest) / DEPTH_BUCKETS || 1;
    const buckets = new Int32Array(DEPTH_BUCKETS + 2);
    const bucket = new Int32Array(count);
    const order = new Int32Array(count);
    this.stamps = new Int32Array(count);
    this.stamp = 0;
    for (let id = 0; id < count; id++) {
      if (id % INDEX_PER_STEP === INDEX_PER_STEP - 1) yield;
      bucket[id] = Math.min(DEPTH_BUCKETS, Math.floor((faces[id * STRIDE + 10]! - this.nearest) / width));
      buckets[bucket[id]! + 1]!++;
    }
    for (let at = 1; at <= DEPTH_BUCKETS; at++) buckets[at]! += buckets[at - 1]!;
    for (let id = 0; id < count; id++) {
      if (id % INDEX_PER_STEP === INDEX_PER_STEP - 1) yield;
      order[buckets[bucket[id]!]!++] = id;
    }
    const levels: (Level | undefined)[] = Array.from({ length: this.finest + 1 }, () => undefined);
    for (let pass = 0; pass < 2; pass++) {
      for (let position = 0; position < count; position++) {
        if (position % INDEX_PER_STEP === INDEX_PER_STEP - 1) yield;
        const id = order[position]!, level = places[id * 2]!, side = 1 << level;
        const grid = (levels[level] ??= { start: new Int32Array(side * side + 1), items: new Int32Array(0), depths: new Float32Array(0), near: new Float64Array(side * side).fill(Infinity) });
        for (let at = id === 0 ? 0 : places[id * 2 - 1]!, end = places[id * 2 + 1]!; at < end; at++) {
          const cell = cells[at]!;
          if (pass === 0) {
            grid.start[cell]!++;
            if (depths[at]! < grid.near[cell]!) grid.near[cell] = depths[at]!;
          } else {
            const place = grid.start[cell]!++;
            grid.items[place] = id;
            grid.depths[place] = depths[at]!;
          }
        }
      }
      for (const [level, grid] of levels.entries()) {
        if (!grid) continue;
        const { start } = grid;
        if (pass === 0) {
          let total = 0;
          for (let cell = 0; cell < start.length; cell++) {
            const size = start[cell]!;
            start[cell] = total;
            total += size;
          }
          levels[level] = { start, items: new Int32Array(total), depths: new Float32Array(total), near: grid.near };
        } else {
          start.copyWithin(1, 0, start.length - 1);
          start[0] = 0;
        }
        yield;
      }
    }
    this.index = { levels, bucket: width };
  }

  /** 📏️ The parameters at which one face covers the edge, merged into the sorted disjoint `covered` runs. */
  private occlude(id: number, edge: Edge, covered: number[]): void {
    const faces = this.faces, at = id * STRIDE;
    const from3 = edge[0], to3 = edge[1], px = from3[0], py = from3[1], pz = from3[2], qx = to3[0], qy = to3[1], qz = to3[2];
    const ax = faces[at]!, ay = faces[at + 1]!, az = faces[at + 2]!, bx = faces[at + 3]!, by = faces[at + 4]!, bz = faces[at + 5]!, cx = faces[at + 6]!, cy = faces[at + 7]!, cz = faces[at + 8]!;
    const area = faces[at + 9]!;
    let low = 0, high = 1;
    const a0 = ((cx - bx) * (py - by) - (cy - by) * (px - bx)) / area, a1 = ((cx - bx) * (qy - by) - (cy - by) * (qx - bx)) / area;
    if (a0 < 0 && a1 < 0) return;
    if (a0 < 0) low = Math.max(low, a0 / (a0 - a1));
    if (a1 < 0) high = Math.min(high, a0 / (a0 - a1));
    if (!(high - low > PARAMETER_TOLERANCE)) return;
    const b0 = ((ax - cx) * (py - cy) - (ay - cy) * (px - cx)) / area, b1 = ((ax - cx) * (qy - cy) - (ay - cy) * (qx - cx)) / area;
    if (b0 < 0 && b1 < 0) return;
    if (b0 < 0) low = Math.max(low, b0 / (b0 - b1));
    if (b1 < 0) high = Math.min(high, b0 / (b0 - b1));
    if (!(high - low > PARAMETER_TOLERANCE)) return;
    const c0 = ((bx - ax) * (py - ay) - (by - ay) * (px - ax)) / area, c1 = ((bx - ax) * (qy - ay) - (by - ay) * (qx - ax)) / area;
    if (c0 < 0 && c1 < 0) return;
    if (c0 < 0) low = Math.max(low, c0 / (c0 - c1));
    if (c1 < 0) high = Math.min(high, c0 / (c0 - c1));
    if (!(high - low > PARAMETER_TOLERANCE)) return;
    const d0 = a0 * az, e0 = b0 * bz, f0 = c0 * cz, d1 = a1 * az, e1 = b1 * bz, f1 = c1 * cz;
    const magnitude = Math.max(1, Math.abs(pz) + Math.abs(d0) + Math.abs(e0) + Math.abs(f0), Math.abs(qz) + Math.abs(d1) + Math.abs(e1) + Math.abs(f1));
    const start = pz - (d0 + e0 + f0), end = qz - (d1 + e1 + f1);
    if (!(Math.max(start + low * (end - start), start + high * (end - start)) > DEPTH_TOLERANCE * (magnitude + faces[at + 11]!))) return;
    if (start < 0 && end < 0) return;
    if (start < 0) low = Math.max(low, start / (start - end));
    if (end < 0) high = Math.min(high, start / (start - end));
    if (!(high - low > PARAMETER_TOLERANCE)) return;
    let from = 0;
    while (from < covered.length && covered[from + 1]! < low - PARAMETER_TOLERANCE) from += 2;
    let to = from;
    while (to < covered.length && covered[to]! <= high + PARAMETER_TOLERANCE) to += 2;
    if (to > from) {
      low = Math.min(low, covered[from]!);
      high = Math.max(high, covered[to - 1]!);
    }
    if (to - from === 2) {
      covered[from] = low;
      covered[from + 1] = high;
    } else if (from === covered.length) covered.push(low, high);
    else covered.splice(from, to - from, low, high);
    if (this.found.length < VEIL_FACES) this.found.push(id);
  }

  *classify(edge: Edge): Generator<void, Span[]> {
    if (!this.index) yield* this.prepare();
    let spans = this.begin(edge);
    while (!spans) {
      yield;
      spans = this.resume();
    }
    return spans;
  }

  /** 🚦️ Starts to classify an edge after `prepare` and returns its spans, or nothing when one bounded step was not enough: then `resume` until it returns them. */
  begin(edge: Edge): Span[] | undefined {
    const { faces, stamps, covered } = this;
    const stamp = (this.stamp = this.stamp === 0x7fffffff ? 1 : this.stamp + 1);
    if (stamp === 1) stamps.fill(0);
    const far = Math.max(edge[0][2], edge[1][2]);
    covered.length = 0;
    this.edge = edge;
    this.found = [];
    for (let at = 0; at < this.veil.length && !full(covered); at++) {
      const id = this.veil[at]!;
      stamps[id] = stamp;
      if (faces[id * STRIDE + 10]! < far) this.occlude(id, edge, covered);
    }
    this.atLevel = 0;
    this.atColumn = this.atRow = this.atItem = -1;
    return this.resume();
  }

  /** ⏯️ One more bounded step of the edge given to `begin`. */
  resume(): Span[] | undefined {
    const { levels, bucket } = this.index!;
    const { faces, stamps, stamp, covered, edge } = this;
    const minX = Math.min(edge[0][0], edge[1][0]), minY = Math.min(edge[0][1], edge[1][1]), maxX = Math.max(edge[0][0], edge[1][0]), maxY = Math.max(edge[0][1], edge[1][1]);
    const far = Math.max(edge[0][2], edge[1][2]);
    let work = 0;
    const dx = (edge[1][0] - edge[0][0]) * this.scale[0], dy = (edge[1][1] - edge[0][1]) * this.scale[1], steep = Math.abs(dy) > Math.abs(dx), depth = edge[0][2], fall = edge[1][2] - depth;
    search: for (let level = this.atLevel; level <= this.finest && !full(covered); level++, this.atColumn = -1) {
      const grid = levels[level];
      if (!grid) continue;
      const shrink = 1 << (this.finest - level), last = (1 << level) - 1;
      const x0 = this.unit(edge[0][0], 0) / shrink, y0 = this.unit(edge[0][1], 1) / shrink, x1 = this.unit(edge[1][0], 0) / shrink, y1 = this.unit(edge[1][1], 1) / shrink;
      const run = x1 - x0, rise = y1 - y0, along = steep ? rise : run, origin = steep ? y0 : x0;
      const lastColumn = this.cell(Math.max(x0, x1) + CELL_PADDING, level);
      for (let column = this.atColumn < 0 ? this.cell(Math.min(x0, x1) - CELL_PADDING, level) : this.atColumn; column <= lastColumn; column++, this.atRow = -1) {
        let a = y0, b = y1;
        if (Math.abs(run) > CELL_PADDING) {
          const low = column === 0 ? Math.min(x0, x1) : Math.max(Math.min(x0, x1), column - CELL_PADDING), high = column === last ? Math.max(x0, x1) : Math.min(Math.max(x0, x1), column + 1 + CELL_PADDING);
          a = y0 + Math.min(1, Math.max(0, (low - x0) / run)) * rise;
          b = y0 + Math.min(1, Math.max(0, (high - x0) / run)) * rise;
        }
        const bottom = this.cell(Math.max(a, b) + CELL_PADDING, level);
        for (let row = this.atRow < 0 ? this.cell(Math.min(a, b) - CELL_PADDING, level) : this.atRow; row <= bottom; row++, this.atItem = -1) {
          if (this.atItem < 0 && ++work > FACES_PER_STEP) return this.suspend(level, column, row, -1);
          const cell = (row << level) + column, place = steep ? row : column;
          if (grid.near[cell]! >= far) continue;
          let enter = 0, leave = 1;
          if (Math.abs(along) > 1) {
            const low = place === 0 ? -Infinity : (place - CELL_PADDING - origin) / along, high = place === last ? Infinity : (place + 1 + CELL_PADDING - origin) / along;
            enter = Math.max(0, along > 0 ? low : place === last ? 0 : high);
            leave = Math.min(1, along > 0 ? high : place === 0 ? 1 : low);
            if (hides(covered, enter, leave)) continue;
          }
          const local = Math.min(far, depth + (fall > 0 ? leave : enter) * fall);
          if (grid.near[cell]! >= local) continue;
          for (let item: number = this.atItem < 0 ? grid.start[cell]! : this.atItem, end = grid.start[cell + 1]!; item < end; item++) {
            if (++work > FACES_PER_STEP) return this.suspend(level, column, row, item);
            if (grid.depths[item]! >= local) {
              if (faces[grid.items[item]! * STRIDE + 10]! - local > bucket) break;
              continue;
            }
            const id = grid.items[item]!, at = id * STRIDE;
            if (stamps[id] === stamp) continue;
            stamps[id] = stamp;
            if (minX > faces[at + 14]! || faces[at + 12]! > maxX || minY > faces[at + 15]! || faces[at + 13]! > maxY) continue;
            this.occlude(id, edge, covered);
            if (full(covered)) break search;
            if (hides(covered, enter, leave)) break;
          }
        }
      }
    }
    if (full(covered)) this.veil = this.found;
    const spans: Span[] = [];
    let start = 0;
    for (let index = 0; index < covered.length; index++) {
      const end = covered[index]!;
      if (end === 1) break;
      if (end - start > PARAMETER_TOLERANCE) spans.push({ range: [start, end], hidden: index % 2 === 1 });
      start = end;
    }
    if (1 - start > PARAMETER_TOLERANCE) spans.push({ range: [start, 1], hidden: covered.length > 0 && covered[covered.length - 1] === 1 });
    return spans;
  }

  private suspend(level: number, column: number, row: number, item: number): undefined {
    this.atLevel = level;
    this.atColumn = column;
    this.atRow = row;
    this.atItem = item;
  }
}

/** 🖍️ Splits a visible span into the parts that border the background and the rest, both as span parameters. */
export function* classifyOutline(occluders: Occluders, [a, b]: Edge): Generator<void, { outline: Interval[]; rest: Interval[] }> {
  const dx = b[0] - a[0], dy = b[1] - a[1];
  const length = Math.hypot(dx, dy);
  if (!(length > 0)) return { outline: [], rest: [[0, 1]] };
  const uncovered: Interval[] = [];
  for (const side of [OUTLINE_OFFSET, -OUTLINE_OFFSET]) {
    const offset = (point: Point): Point => [point[0] - (dy / length) * side, point[1] + (dx / length) * side, FAR_DEPTH];
    for (const span of yield* occluders.classify([offset(a), offset(b)])) {
      if (!span.hidden) uncovered.push(span.range);
    }
  }
  const union: Interval[] = [];
  for (const [start, end] of uncovered.sort(([x], [y]) => x - y)) {
    const last = union[union.length - 1];
    if (last && start - last[1] <= PARAMETER_TOLERANCE) last[1] = Math.max(last[1], end);
    else union.push([start, end]);
  }
  const outline = union.filter(([start, end]) => (start <= PARAMETER_TOLERANCE && end >= 1 - PARAMETER_TOLERANCE) || (end - start) * length >= OUTLINE_MINIMUM);
  const rest: Interval[] = [];
  let cursor = 0;
  for (const [start, end] of [...outline, [1, 1] as Interval]) {
    if (start - cursor > PARAMETER_TOLERANCE) rest.push([cursor, start]);
    cursor = end;
  }
  return { outline, rest };
}

/** 🪶 Finds view-dependent silhouettes omitted by the one-degree crease extractor. */
export class SmoothSilhouettes {
  private readonly edges = new Map<string, { incidents: { points: Edge; normal: Point; facing: number; forward: boolean }[]; emitted: boolean }>();

  add(points: Triangle, facing: number): Edge[] {
    const scan = this.addSteps(points, facing);
    let step = scan.next();
    while (!step.done) step = scan.next();
    return step.value;
  }

  /** 🪜 Adds a face while yielding during high-valence comparisons. */
  *addSteps(points: Triangle, facing: number): Generator<void, Edge[]> {
    let work = 0;
    const [a, b, c] = points;
    const u = a.map((value, i) => b[i]! - value), v = a.map((value, i) => c[i]! - value);
    const n: Point = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const length = Math.hypot(...n);
    if (!length || !Number.isFinite(length) || !Number.isFinite(facing)) return [];
    const normal: Point = [n[0] / length, n[1] / length, n[2] / length];
    const key = (point: Point) => point.map((value) => value === 0 ? 0 : value).join(",");
    const result: Edge[] = [];
    for (let i = 0; i < 3; i++) {
      const from = points[i]!, to = points[(i + 1) % 3]!;
      const a = key(from), b = key(to);
      if (a === b) continue;
      const forward = a < b;
      const name = forward ? a + ":" + b : b + ":" + a;
      const entry = this.edges.get(name) ?? { incidents: [], emitted: false };
      if (!entry.emitted) {
        for (const prior of entry.incidents) {
          if (++work % FACES_PER_STEP === 0) yield;
          const orientation = forward === prior.forward ? -1 : 1;
          const dot = orientation * (normal[0] * prior.normal[0] + normal[1] * prior.normal[1] + normal[2] * prior.normal[2]);
          if (facing * prior.facing * orientation <= 0 && (facing !== 0 || prior.facing !== 0) && dot > Math.cos(Math.PI / 180)) {
            result.push(prior.points);
            entry.emitted = true;
            break;
          }
        }
        if (!entry.emitted) entry.incidents.push({ points: [from, to], normal, facing, forward });
      }
      this.edges.set(name, entry);
    }
    return result;
  }

  /** 🧵 Streams exact boundary and crease edges, excluding emitted silhouettes. */
  *boundariesAndCreases(): Generator<Edge | undefined> {
    let work = 0;
    for (const entry of this.edges.values()) {
      if (entry.emitted || entry.incidents.length === 0) { yield undefined; continue; }
      const incidents = entry.incidents;
      let crease = incidents.length === 1;
      for (let i = 0; i < incidents.length && !crease; i++) {
        for (let j = i + 1; j < incidents.length; j++) {
          if (++work % FACES_PER_STEP === 0) yield undefined;
          const a = incidents[i]!, b = incidents[j]!;
          const direction = a.forward === b.forward ? -1 : 1;
          const dot = direction * (a.normal[0] * b.normal[0] + a.normal[1] * b.normal[1] + a.normal[2] * b.normal[2]);
          if (dot <= Math.cos(Math.PI / 180)) { crease = true; break; }
        }
      }
      yield crease ? incidents[0]!.points : undefined;
    }
  }
}
