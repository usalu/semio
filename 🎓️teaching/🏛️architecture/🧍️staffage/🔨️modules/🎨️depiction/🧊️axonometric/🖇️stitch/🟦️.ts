/** 🖇️ Stitching of fragments into clean vector paths: the union of non-overlapping convex polygons by cancelling shared edges, and the chaining of segments into polylines.
 *
 * Points are matched on a grid of `quantum` (a point is the integer pair of its rounded coordinates), so fragments that were cut separately at the same place meet exactly. The union keeps every polygon orientation (counter-clockwise polygons give counter-clockwise outlines and clockwise holes), which is what a non-zero fill needs; vertices on a straight line are dropped.
 */
import { Polygons } from "../📐️visibility/🟦️.ts";
import * as portable from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 📍️ A ring or polyline as flat `x, y` pairs; `closed` rings do not repeat the first point. */
export type Path = { readonly points: readonly number[]; readonly closed: boolean };

const PAIR = 2 ** 26;

/** 🪪️ Numbers the points of one stitching run: points on the same grid cell of `quantum` share a number, in order of first appearance, and keep the coordinates of the first. */
class Points {
  private slots = new Int32Array(64);
  private cells = new Float64Array(64);
  readonly xy: number[] = [];
  private count = 0;
  private readonly quantum: number;

  constructor(quantum: number) {
    this.quantum = quantum;
  }

  id(x: number, y: number): number {
    const cx = Math.round(x / this.quantum), cy = Math.round(y / this.quantum);
    let mask = this.slots.length - 1;
    let at = hashOf(cx, cy) & mask;
    for (let found = this.slots[at]!; found !== 0; found = this.slots[at]!) {
      if (this.cells[2 * found - 2] === cx && this.cells[2 * found - 1] === cy) return found - 1;
      at = (at + 1) & mask;
    }
    const id = this.count++;
    this.slots[at] = id + 1;
    if (2 * id + 2 > this.cells.length) {
      const grown = new Float64Array(2 * this.cells.length);
      grown.set(this.cells);
      this.cells = grown;
    }
    this.cells[2 * id] = cx;
    this.cells[2 * id + 1] = cy;
    this.xy.push(x, y);
    if (2 * this.count > this.slots.length) {
      this.slots = new Int32Array(2 * this.slots.length);
      mask = this.slots.length - 1;
      for (let i = 0; i < this.count; i++) {
        let to = hashOf(this.cells[2 * i]!, this.cells[2 * i + 1]!) & mask;
        while (this.slots[to] !== 0) to = (to + 1) & mask;
        this.slots[to] = i + 1;
      }
    }
    return id;
  }

  flat(ids: readonly number[]): number[] {
    const out = new Array<number>(2 * ids.length);
    for (let i = 0; i < ids.length; i++) {
      out[2 * i] = this.xy[2 * ids[i]!]!;
      out[2 * i + 1] = this.xy[2 * ids[i]! + 1]!;
    }
    return out;
  }
}

const hashOf = (x: number, y: number): number => Math.imul((x | 0) ^ Math.imul((x / 4294967296) | 0, 0x27d4eb2f), 0x9e3779b1) ^ Math.imul((y | 0) ^ ((y / 4294967296) | 0), 0x85ebca6b) ^ (Math.imul(y | 0, 0x9e3779b1) >>> 15);

function straighten(points: readonly number[], closed: boolean, tolerance: number): number[] {
  const n = points.length / 2;
  if (n < 3) return [...points];
  const keep: number[] = [];
  for (let i = 0; i < n; i++) {
    if (!closed && (i === 0 || i === n - 1)) {
      keep.push(points[2 * i]!, points[2 * i + 1]!);
      continue;
    }
    const p = (i + n - 1) % n, q = (i + 1) % n;
    const ax = points[2 * i]! - points[2 * p]!, ay = points[2 * i + 1]! - points[2 * p + 1]!;
    const bx = points[2 * q]! - points[2 * i]!, by = points[2 * q + 1]! - points[2 * i + 1]!;
    const cross = ax * by - ay * bx;
    const along = ax * bx + ay * by;
    if (Math.abs(cross) <= tolerance * portable.hypot(ax, ay, bx, by) && along > 0) continue;
    keep.push(points[2 * i]!, points[2 * i + 1]!);
  }
  return keep;
}

/** 🧩️ The union outline of non-overlapping polygons (separate arrays or packed {@link Polygons}): shared edges cancel, the remaining directed edges are walked into closed rings. */
export function unionOf(polygons: readonly (readonly number[])[] | Polygons, quantum: number): Path[] {
  const points = new Points(quantum);
  const edges = new Map<number, number>();
  const ids: number[] = [];
  const add = (xy: ArrayLike<number>, from: number, length: number): void => {
    const n = length / 2;
    if (n < 3) return;
    ids.length = n;
    for (let i = 0; i < n; i++) ids[i] = points.id(xy[from + 2 * i]!, xy[from + 2 * i + 1]!);
    for (let i = 0; i < n; i++) {
      const u = ids[i]!, v = ids[(i + 1) % n]!;
      if (u === v) continue;
      const opposite = edges.get(v * PAIR + u);
      if (opposite !== undefined && opposite > 0) {
        edges.set(v * PAIR + u, opposite - 1);
        continue;
      }
      const slot = u * PAIR + v;
      edges.set(slot, (edges.get(slot) ?? 0) + 1);
    }
  };
  if (polygons instanceof Polygons) for (let i = 0, from = 0; i < polygons.count; from = polygons.ends[i++]!) add(polygons.points, from, polygons.ends[i]! - from);
  else for (const polygon of polygons) add(polygon, 0, polygon.length);
  const outgoing = new Map<number, number[]>();
  for (const [slot, times] of edges) {
    if (times === 0) continue;
    const u = Math.floor(slot / PAIR), v = slot - u * PAIR;
    const list = outgoing.get(u) ?? outgoing.set(u, []).get(u)!;
    for (let i = 0; i < times; i++) list.push(v);
  }
  const rings: Path[] = [];
  for (const [start, targets] of outgoing) {
    while (targets.length > 0) {
      const ring: number[] = [start];
      let at = targets.pop()!;
      let guard = 0;
      while (at !== start && guard++ < 1_000_000) {
        ring.push(at);
        const next = outgoing.get(at);
        if (next === undefined || next.length === 0) break;
        at = next.pop()!;
      }
      if (at !== start || ring.length < 3) continue;
      const straight = straighten(points.flat(ring), true, 1e-9);
      if (straight.length >= 6) rings.push({ points: straight, closed: true });
    }
  }
  return rings;
}

/** 🔗️ The polylines of a set of segments (flat `x0, y0, x1, y1`): chains through points of degree two, so a junction ends a polyline; a chain that returns to its start is closed. Segments of zero length are dropped. */
export function chainOf(segments: readonly (readonly [number, number, number, number])[], quantum: number): Path[] {
  const points = new Points(quantum);
  const around = new Map<number, number[]>();
  const kept: { a: number; b: number }[] = [];
  const seen = new Set<number>();
  for (const [x0, y0, x1, y1] of segments) {
    if (Math.round(x0 / quantum) === Math.round(x1 / quantum) && Math.round(y0 / quantum) === Math.round(y1 / quantum)) continue;
    const a = points.id(x0, y0), b = points.id(x1, y1);
    const pair = a < b ? a * PAIR + b : b * PAIR + a;
    if (seen.has(pair)) continue;
    seen.add(pair);
    const id = kept.push({ a, b }) - 1;
    (around.get(a) ?? around.set(a, []).get(a)!).push(id);
    (around.get(b) ?? around.set(b, []).get(b)!).push(id);
  }
  const used = new Uint8Array(kept.length);
  const walk = (from: number, first: number): { ids: number[]; end: number } => {
    const ids = [from];
    let at = from;
    let edge = first;
    for (;;) {
      used[edge] = 1;
      const e = kept[edge]!;
      at = e.a === at ? e.b : e.a;
      ids.push(at);
      const list = around.get(at)!;
      if (list.length !== 2) break;
      const next = list[0] === edge ? list[1]! : list[0]!;
      if (used[next] === 1) break;
      edge = next;
    }
    return { ids, end: at };
  };
  const paths: Path[] = [];
  const emit = (ids: number[], closed: boolean): void => {
    const flat = points.flat(ids);
    const straight = straighten(closed ? flat.slice(0, -2) : flat, closed, 1e-9);
    if (straight.length >= 4) paths.push({ points: straight, closed });
  };
  for (const [id, list] of around) {
    if (list.length === 2) continue;
    for (const edge of list) if (used[edge] === 0) emit(walk(id, edge).ids, false);
  }
  for (let e = 0; e < kept.length; e++) {
    if (used[e] === 1) continue;
    const { ids } = walk(kept[e]!.a, e);
    emit(ids, ids[0] === ids[ids.length - 1]);
  }
  return paths;
}
