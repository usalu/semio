/** 📐️ Exact hidden-surface and hidden-line removal of an orthographic view of triangles, in vector form: no raster, no z-buffer.
 *
 * View space is right-handed with `x` to the right, `y` up and `z` towards the viewer (larger is nearer); a triangle is front-facing when its counter-clockwise winding in `(x, y)` is positive, which is the outward winding of the kernel tessellator.
 * Every opaque front-facing triangle is an occluder; glass triangles hide nothing. The depth of a triangle is an affine function of `(x, y)`, so everything below is exact up to the tolerance `eps`:
 *
 * - {@link Visibility.fragments}: the visible part of a triangle as convex polygons. The triangle is cut against every nearer overlapping occluder in order of nearness; where the depth difference of the two planes changes sign inside the overlap (interpenetration) the overlap is split along the intersection line of the planes, so interpenetrating and cyclically overlapping solids come out right without any ordering assumption. Coplanar overlaps are decided by index, so exactly one triangle stays.
 * - {@link Visibility.hidden}: the stretches of a 3D segment hidden by occluders as parameter intervals; the visible rest is the stroke (Appel/Galimberti-Montanari hidden-line removal with exact interval arithmetic along the segment).
 *
 * A uniform grid over the projected bounding boxes bounds the candidates of each query; its cells list the occluders nearest first, so a query stops at the first one that lies behind what it asks about. A triangle that one nearer occluder covers entirely is left out at once, a piece is only cut by an occluder that reaches into it, and all cutting happens in reused typed buffers. The order of everything is by nearness and index, so the result is deterministic.
 *
 * @see https://doi.org/10.1145/1468075.1468082 — Appel, "The notion of quantitative invisibility and the machine rendering of solids"
 */
import * as portable from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 🔺️ Triangles in view space: `vertices` holds `x, y, z` per vertex, `indices` three vertices per triangle (counter-clockwise outward), `opaque` is 1 for an occluder and 0 for glass. */
export type Triangles = { readonly vertices: Float64Array; readonly indices: Uint32Array; readonly opaque: Uint8Array };

/** 📏️ The tolerances of one visibility computation, in the unit of the view space (metres). */
export type Tolerance = { readonly depth: number; readonly area: number };

/** 🔬️ The default tolerance for a scene of `extent` metres: depth 1e-9 of the extent (at least 1e-9 m) and area 1e-12 of its square. */
export const toleranceOf = (extent: number): Tolerance => ({ depth: Math.max(1e-9, 1e-9 * extent), area: Math.max(1e-14, 1e-12 * extent * extent) });

const STRIDE_BOX = 6;
const STRIDE_PIECE = 4;

/** 🧺️ Polygons packed one after the other: `points` holds flat `x, y` pairs, polygon `i` ends before `points[ends[i]]`. */
export class Polygons {
  points = new Float64Array(256);
  ends = new Int32Array(32);
  boxes = new Float64Array(32 * STRIDE_PIECE);
  count = 0;
  length = 0;

  clear(): void {
    this.count = 0;
    this.length = 0;
  }

  /** 📥️ Appends the first `length` numbers of `source` from `from` as one polygon and keeps its bounding box. */
  push(source: ArrayLike<number>, from: number, length: number): void {
    if (this.length + length > this.points.length) {
      const grown = new Float64Array(Math.max(2 * this.points.length, this.length + length));
      grown.set(this.points.subarray(0, this.length));
      this.points = grown;
    }
    if (this.count === this.ends.length) {
      const ends = new Int32Array(2 * this.count);
      ends.set(this.ends);
      this.ends = ends;
      const boxes = new Float64Array(2 * this.count * STRIDE_PIECE);
      boxes.set(this.boxes);
      this.boxes = boxes;
    }
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    const points = this.points;
    for (let i = 0; i < length; i += 2) {
      const x = source[from + i]!, y = source[from + i + 1]!;
      points[this.length + i] = x;
      points[this.length + i + 1] = y;
      if (x < x0) x0 = x;
      if (x > x1) x1 = x;
      if (y < y0) y0 = y;
      if (y > y1) y1 = y;
    }
    const box = this.count * STRIDE_PIECE;
    this.boxes[box] = x0;
    this.boxes[box + 1] = y0;
    this.boxes[box + 2] = x1;
    this.boxes[box + 3] = y1;
    this.length += length;
    this.ends[this.count++] = this.length;
  }

  /** 📤️ The polygons as separate arrays. */
  toArrays(): number[][] {
    const out: number[][] = [];
    for (let i = 0, from = 0; i < this.count; from = this.ends[i++]!) out.push(Array.from(this.points.subarray(from, this.ends[i]!)));
    return out;
  }
}

function areaOf(poly: Float64Array, length: number): number {
  let s = 0;
  for (let i = 0, j = length - 2; i < length; j = i, i += 2) s += poly[j]! * poly[i + 1]! - poly[i]! * poly[j + 1]!;
  return s / 2;
}

/** ✂️ Splits a convex polygon (flat `x, y` pairs) by the line `a x + b y + c = 0` into the part with value ≥ 0 (`inside`) and the part with value ≤ 0 (`outside`); returns their lengths through `cut`. */
function split(poly: Float64Array, length: number, a: number, b: number, c: number, inside: Float64Array, outside: Float64Array, cut: Int32Array): void {
  let i0 = 0, o0 = 0;
  let px = poly[length - 2]!;
  let py = poly[length - 1]!;
  let pv = a * px + b * py + c;
  for (let i = 0; i < length; i += 2) {
    const x = poly[i]!;
    const y = poly[i + 1]!;
    const v = a * x + b * y + c;
    if ((v > 0 && pv < 0) || (v < 0 && pv > 0)) {
      const t = pv / (pv - v);
      const ix = px + (x - px) * t;
      const iy = py + (y - py) * t;
      inside[i0++] = ix;
      inside[i0++] = iy;
      outside[o0++] = ix;
      outside[o0++] = iy;
    }
    if (v >= 0) {
      inside[i0++] = x;
      inside[i0++] = y;
    }
    if (v <= 0) {
      outside[o0++] = x;
      outside[o0++] = y;
    }
    px = x;
    py = y;
    pv = v;
  }
  cut[0] = i0;
  cut[1] = o0;
}

/** 🧊️ The visibility structure of a set of triangles in view space. */
export class Visibility {
  private readonly live: Uint8Array;
  private readonly tri: Float64Array;
  private readonly plane: Float64Array;
  private readonly box: Float64Array;
  private readonly cellX: number;
  private readonly cellY: number;
  private readonly size: number;
  private readonly originX: number;
  private readonly originY: number;
  private readonly start: Uint32Array;
  private readonly items: Uint32Array;
  private readonly order: Uint32Array;
  private readonly stamp: Int32Array;
  private clock = 0;
  private near = new Int32Array(1024);
  private pieces = new Polygons();
  private next = new Polygons();
  private rest = new Float64Array(64);
  private inner = new Float64Array(64);
  private keeping = new Float64Array(64);
  private readonly outers: Float64Array[] = [new Float64Array(64), new Float64Array(64), new Float64Array(64)];
  private readonly cut = new Int32Array(2);
  private readonly outer = new Int32Array(3);
  private from = new Float64Array(64);

  readonly triangles: Triangles;
  readonly tolerance: Tolerance;
  constructor(triangles: Triangles, tolerance: Tolerance) {
    this.triangles = triangles;
    this.tolerance = tolerance;
    const n = triangles.indices.length / 3;
    this.live = new Uint8Array(n);
    this.tri = new Float64Array(6 * n);
    this.plane = new Float64Array(3 * n);
    this.box = new Float64Array(STRIDE_BOX * n);
    const v = triangles.vertices;
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity, sizeSum = 0, lives = 0, occluders = 0;
    for (let t = 0; t < n; t++) {
      const i0 = triangles.indices[3 * t]! * 3, i1 = triangles.indices[3 * t + 1]! * 3, i2 = triangles.indices[3 * t + 2]! * 3;
      const x0 = v[i0]!, y0 = v[i0 + 1]!, z0 = v[i0 + 2]!, x1 = v[i1]!, y1 = v[i1 + 1]!, z1 = v[i1 + 2]!, x2 = v[i2]!, y2 = v[i2 + 1]!, z2 = v[i2 + 2]!;
      const ux = x1 - x0, uy = y1 - y0, uz = z1 - z0, wx = x2 - x0, wy = y2 - y0, wz = z2 - z0;
      const nz = ux * wy - uy * wx;
      const nx = uy * wz - uz * wy;
      const ny = uz * wx - ux * wz;
      const length = portable.hypot(nx, ny, nz);
      if (!(nz > tolerance.area * 2) || nz < 1e-7 * length) continue;
      this.live[t] = 1;
      if (triangles.opaque[t] === 1) occluders++;
      this.tri.set([x0, y0, x1, y1, x2, y2], 6 * t);
      const a = -nx / nz;
      const b = -ny / nz;
      this.plane.set([a, b, z0 - a * x0 - b * y0], 3 * t);
      const bx0 = Math.min(x0, x1, x2), bx1 = Math.max(x0, x1, x2), by0 = Math.min(y0, y1, y2), by1 = Math.max(y0, y1, y2);
      this.box.set([bx0, by0, bx1, by1, Math.min(z0, z1, z2), Math.max(z0, z1, z2)], STRIDE_BOX * t);
      minX = Math.min(minX, bx0); minY = Math.min(minY, by0); maxX = Math.max(maxX, bx1); maxY = Math.max(maxY, by1);
      sizeSum += Math.max(bx1 - bx0, by1 - by0);
      lives++;
    }
    const mean = lives === 0 ? 1 : sizeSum / lives;
    const spanX = Math.max(maxX - minX, 1e-9), spanY = Math.max(maxY - minY, 1e-9);
    const cell = Math.max(mean * 2, Math.sqrt((spanX * spanY) / 1_000_000), 1e-9);
    this.size = cell;
    this.originX = Number.isFinite(minX) ? minX : 0;
    this.originY = Number.isFinite(minY) ? minY : 0;
    this.cellX = Math.max(1, Math.ceil(spanX / cell) + 1);
    this.cellY = Math.max(1, Math.ceil(spanY / cell) + 1);
    const order = new Uint32Array(occluders);
    for (let t = 0, at = 0; t < n; t++) if (this.live[t] === 1 && triangles.opaque[t] === 1) order[at++] = t;
    order.sort((p, q) => this.box[STRIDE_BOX * q + 5]! - this.box[STRIDE_BOX * p + 5]! || p - q);
    this.order = order;
    this.stamp = new Int32Array(occluders);
    const cells = this.cellX * this.cellY;
    const counts = new Uint32Array(cells + 1);
    const each = (t: number, visit: (cell: number) => void): void => {
      const c0 = Math.floor((this.box[STRIDE_BOX * t]! - this.originX) / cell), c1 = Math.floor((this.box[STRIDE_BOX * t + 2]! - this.originX) / cell);
      const r0 = Math.floor((this.box[STRIDE_BOX * t + 1]! - this.originY) / cell), r1 = Math.floor((this.box[STRIDE_BOX * t + 3]! - this.originY) / cell);
      for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) visit(r * this.cellX + c);
    };
    for (let rank = 0; rank < occluders; rank++) each(order[rank]!, (c) => void counts[c + 1]!++);
    for (let c = 0; c < cells; c++) counts[c + 1]! += counts[c]!;
    this.start = counts;
    this.items = new Uint32Array(counts[cells]!);
    const fill = counts.slice(0, cells);
    for (let rank = 0; rank < occluders; rank++) each(order[rank]!, (c) => void (this.items[fill[c]!++] = rank));
  }

  /** 👁️ Whether triangle `t` is front-facing and big enough to be drawn. */
  isLive(t: number): boolean {
    return this.live[t] === 1;
  }

  /** 🔎️ The occluders that may hide triangle `t`, nearest first, as ranks in `near`; `-1` when one of them covers it entirely. */
  private nearer(t: number): number {
    const { depth: eps } = this.tolerance;
    const box = this.box, at = STRIDE_BOX * t;
    const bx0 = box[at]!, by0 = box[at + 1]!, bx1 = box[at + 2]!, by1 = box[at + 3]!, minZ = box[at + 4]!;
    const stamp = ++this.clock;
    const c0 = Math.max(0, Math.floor((bx0 - this.originX) / this.size)), c1 = Math.min(this.cellX - 1, Math.floor((bx1 - this.originX) / this.size));
    const r0 = Math.max(0, Math.floor((by0 - this.originY) / this.size)), r1 = Math.min(this.cellY - 1, Math.floor((by1 - this.originY) / this.size));
    let count = 0;
    for (let r = r0; r <= r1; r++)
      for (let c = c0; c <= c1; c++) {
        const cell = r * this.cellX + c;
        for (let k = this.start[cell]!; k < this.start[cell + 1]!; k++) {
          const rank = this.items[k]!;
          const o = this.order[rank]!, b = STRIDE_BOX * o;
          if (!(box[b + 5]! > minZ - eps)) break;
          if (this.stamp[rank] === stamp) continue;
          this.stamp[rank] = stamp;
          if (o === t || !(box[b]! < bx1 && box[b + 2]! > bx0 && box[b + 1]! < by1 && box[b + 3]! > by0)) continue;
          if (box[b]! <= bx0 && box[b + 2]! >= bx1 && box[b + 1]! <= by0 && box[b + 3]! >= by1 && this.covers(o, t)) return -1;
          if (count === this.near.length) {
            const grown = new Int32Array(2 * count);
            grown.set(this.near);
            this.near = grown;
          }
          this.near[count++] = rank;
        }
      }
    this.near.subarray(0, count).sort();
    return count;
  }

  private covers(c: number, t: number): boolean {
    const { depth: eps } = this.tolerance;
    const tri = this.tri, C = 6 * c, T = 6 * t;
    const da = this.plane[3 * c]! - this.plane[3 * t]!, db = this.plane[3 * c + 1]! - this.plane[3 * t + 1]!, dc = this.plane[3 * c + 2]! - this.plane[3 * t + 2]!;
    for (let k = 0; k < 6; k += 2) if (!(da * tri[T + k]! + db * tri[T + k + 1]! + dc > eps)) return false;
    for (let k = 0; k < 3; k++) {
      const px = tri[C + 2 * k]!, py = tri[C + 2 * k + 1]!, qx = tri[C + 2 * ((k + 1) % 3)]!, qy = tri[C + 2 * ((k + 1) % 3) + 1]!;
      const a = -(qy - py), b = qx - px, offset = -(a * px + b * py);
      for (let v = 0; v < 6; v += 2) if (!(a * tri[T + v]! + b * tri[T + v + 1]! + offset >= 0)) return false;
    }
    return true;
  }

  private reserve(length: number): void {
    if (length + 8 <= this.from.length) return;
    const size = 2 * (length + 8);
    this.from = new Float64Array(size);
    this.rest = new Float64Array(size);
    this.inner = new Float64Array(size);
    this.keeping = new Float64Array(size);
    for (let k = 0; k < 3; k++) this.outers[k] = new Float64Array(size);
  }

  /** 🧩️ The visible part of triangle `t` as convex polygons (flat counter-clockwise `x, y` pairs), empty when it is hidden or not live. */
  fragments(t: number): number[][] {
    const out = new Polygons();
    this.fragmentsInto(t, out);
    return out.toArrays();
  }

  /** 🧺️ {@link Visibility.fragments} appended to `out`; returns how many polygons were added. */
  fragmentsInto(t: number, out: Polygons): number {
    if (this.live[t] !== 1) return 0;
    const count = this.nearer(t);
    if (count < 0) return 0;
    const { depth: eps, area: minArea } = this.tolerance;
    const tri = this.tri, box = this.box;
    const pa = this.plane[3 * t]!, pb = this.plane[3 * t + 1]!, pc = this.plane[3 * t + 2]!;
    let pieces = this.pieces, next = this.next;
    pieces.clear();
    pieces.push(tri, 6 * t, 6);
    for (let n = 0; n < count && pieces.count > 0; n++) {
      const c = this.order[this.near[n]!]!;
      const C = 6 * c;
      const ca = this.plane[3 * c]!, cb = this.plane[3 * c + 1]!, cc = this.plane[3 * c + 2]!;
      const da = ca - pa, db = cb - pb, dc = cc - pc;
      let nearest = -Infinity, farthest = Infinity;
      for (let k = 0; k < 3; k++) {
        const d = da * tri[C + 2 * k]! + db * tri[C + 2 * k + 1]! + dc;
        if (d > nearest) nearest = d;
        if (d < farthest) farthest = d;
      }
      const coplanar = nearest <= eps && farthest >= -eps;
      if (nearest <= eps && !(coplanar && c < t)) continue;
      const hideAll = coplanar || farthest > eps;
      const cx0 = box[STRIDE_BOX * c]!, cy0 = box[STRIDE_BOX * c + 1]!, cx1 = box[STRIDE_BOX * c + 2]!, cy1 = box[STRIDE_BOX * c + 3]!;
      let touched = false;
      next.clear();
      for (let i = 0, from = 0; i < pieces.count; from = pieces.ends[i++]!) {
        const length = pieces.ends[i]! - from;
        const p = STRIDE_PIECE * i;
        const points = pieces.points;
        let apart = pieces.boxes[p]! > cx1 || pieces.boxes[p + 2]! < cx0 || pieces.boxes[p + 1]! > cy1 || pieces.boxes[p + 3]! < cy0;
        for (let k = 0; k < 3 && !apart; k++) {
          const px = tri[C + 2 * k]!, py = tri[C + 2 * k + 1]!, qx = tri[C + 2 * ((k + 1) % 3)]!, qy = tri[C + 2 * ((k + 1) % 3) + 1]!;
          const a = -(qy - py), b = qx - px, offset = -(a * px + b * py);
          apart = true;
          for (let v = from; v < from + length; v += 2)
            if (a * points[v]! + b * points[v + 1]! + offset > 0) {
              apart = false;
              break;
            }
        }
        if (apart) {
          next.push(points, from, length);
          continue;
        }
        this.reserve(length);
        for (let v = 0; v < length; v++) this.from[v] = points[from + v]!;
        let rem = this.from, size = length;
        let any = true;
        this.outer.fill(0);
        for (let k = 0; k < 3 && any; k++) {
          const px = tri[C + 2 * k]!, py = tri[C + 2 * k + 1]!, qx = tri[C + 2 * ((k + 1) % 3)]!, qy = tri[C + 2 * ((k + 1) % 3) + 1]!;
          const a = -(qy - py), b = qx - px;
          split(rem, size, a, b, -(a * px + b * py), this.inner, this.outers[k]!, this.cut);
          const off = this.cut[1]!;
          if (off >= 6 && Math.abs(areaOf(this.outers[k]!, off)) > minArea) this.outer[k] = off;
          size = this.cut[0]!;
          const spare = this.rest;
          this.rest = this.inner;
          this.inner = spare;
          rem = this.rest;
          any = size >= 6;
        }
        if (!any || Math.abs(areaOf(rem, size)) <= minArea) {
          next.push(pieces.points, from, length);
          continue;
        }
        touched = true;
        for (let k = 0; k < 3; k++) if (this.outer[k]! > 0) next.push(this.outers[k]!, 0, this.outer[k]!);
        if (hideAll) continue;
        split(rem, size, da, db, dc, this.inner, this.keeping, this.cut);
        const kept = this.cut[1]!;
        if (kept >= 6 && Math.abs(areaOf(this.keeping, kept)) > minArea) next.push(this.keeping, 0, kept);
      }
      if (!touched && next.count === pieces.count) continue;
      const spare = pieces;
      pieces = next;
      next = spare;
    }
    this.pieces = pieces;
    this.next = next;
    for (let i = 0, from = 0; i < pieces.count; from = pieces.ends[i++]!) out.push(pieces.points, from, pieces.ends[i]! - from);
    return pieces.count;
  }

  /** 🙈️ The parameter intervals `[t0, t1]` of the segment `a → b` (view-space points) hidden by occluders, merged and sorted. `except` lists triangles that never hide it (the triangles the segment belongs to). */
  hidden(a: readonly [number, number, number], b: readonly [number, number, number], except: ReadonlySet<number> | readonly number[] = []): [number, number][] {
    const { depth: eps } = this.tolerance;
    const skipped = Array.isArray(except) ? (except as readonly number[]) : [...(except as ReadonlySet<number>)];
    const dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2];
    const x0 = Math.min(a[0], b[0]), x1 = Math.max(a[0], b[0]), y0 = Math.min(a[1], b[1]), y1 = Math.max(a[1], b[1]), z0 = Math.min(a[2], b[2]);
    const merged: [number, number][] = [];
    const tri = this.tri, box = this.box;
    const stamp = ++this.clock;
    const c0 = Math.max(0, Math.floor((x0 - this.originX) / this.size)), c1 = Math.min(this.cellX - 1, Math.floor((x1 - this.originX) / this.size));
    const r0 = Math.max(0, Math.floor((y0 - this.originY) / this.size)), r1 = Math.min(this.cellY - 1, Math.floor((y1 - this.originY) / this.size));
    for (let r = r0; r <= r1; r++)
      for (let column = c0; column <= c1; column++) {
        const cell = r * this.cellX + column;
        for (let n = this.start[cell]!; n < this.start[cell + 1]!; n++) {
          const rank = this.items[n]!;
          const c = this.order[rank]!, at = STRIDE_BOX * c;
          if (!(box[at + 5]! > z0 + eps)) break;
          if (this.stamp[rank] === stamp) continue;
          this.stamp[rank] = stamp;
          if (!(box[at]! <= x1 && box[at + 2]! >= x0 && box[at + 1]! <= y1 && box[at + 3]! >= y0) || skipped.includes(c)) continue;
          const C = 6 * c;
          let t0 = 0, t1 = 1;
          for (let k = 0; k < 3 && t0 < t1; k++) {
            const px = tri[C + 2 * k]!, py = tri[C + 2 * k + 1]!, qx = tri[C + 2 * ((k + 1) % 3)]!, qy = tri[C + 2 * ((k + 1) % 3) + 1]!;
            const ha = -(qy - py), hb = qx - px, hc = -(ha * px + hb * py);
            const v0 = ha * a[0] + hb * a[1] + hc;
            const rate = ha * dx + hb * dy;
            if (Math.abs(rate) < 1e-18) {
              if (v0 < 0) t1 = t0;
              continue;
            }
            const t = -v0 / rate;
            if (rate > 0) t0 = Math.max(t0, t);
            else t1 = Math.min(t1, t);
          }
          if (!(t1 - t0 > 1e-9)) continue;
          const ca = this.plane[3 * c]!, cb = this.plane[3 * c + 1]!, cc = this.plane[3 * c + 2]!;
          const f0 = ca * (a[0] + dx * t0) + cb * (a[1] + dy * t0) + cc - (a[2] + dz * t0);
          const f1 = ca * (a[0] + dx * t1) + cb * (a[1] + dy * t1) + cc - (a[2] + dz * t1);
          if (f0 <= eps && f1 <= eps) continue;
          let from = t0, to = t1;
          if (!(f0 > eps && f1 > eps)) {
            const cross = t0 + (-f0 / (f1 - f0)) * (t1 - t0);
            if (f0 > eps) to = cross;
            else from = cross;
          }
          let at0 = 0;
          while (at0 < merged.length && merged[at0]![1] + 1e-9 < from) at0++;
          let at1 = at0;
          while (at1 < merged.length && merged[at1]![0] <= to + 1e-9) at1++;
          if (at1 > at0) {
            from = Math.min(from, merged[at0]![0]);
            to = Math.max(to, merged[at1 - 1]![1]);
          }
          merged.splice(at0, at1 - at0, [from, to]);
          if (from <= 1e-9 && 1 - to <= 1e-9) return merged;
        }
      }
    return merged;
  }

  /** 🦄 The visible parameter intervals of a segment: the complement of {@link Visibility.hidden} in `[0, 1]`, without slivers shorter than `minLength` (in the unit of the segment parameter times its length). */
  visible(a: readonly [number, number, number], b: readonly [number, number, number], except: ReadonlySet<number> | readonly number[] = []): [number, number][] {
    const hidden = this.hidden(a, b, except);
    const out: [number, number][] = [];
    let cursor = 0;
    for (const [h0, h1] of hidden) {
      if (h0 - cursor > 1e-9) out.push([cursor, h0]);
      cursor = Math.max(cursor, h1);
    }
    if (1 - cursor > 1e-9) out.push([cursor, 1]);
    return out;
  }
}
