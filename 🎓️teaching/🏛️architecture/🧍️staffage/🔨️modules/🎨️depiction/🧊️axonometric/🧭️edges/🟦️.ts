/** 🧭️ The candidate lines of an orthographic view of a triangle soup: silhouette, crease and boundary edges of every body and the curves where two bodies interpenetrate. Which parts of them are visible is decided by `../📐️visibility`.
 *
 * Everything is in view space (`x` right, `y` up, `z` towards the viewer, counter-clockwise outward triangles). Vertices are welded per part on a grid of `1e-7` m, so the hard-normal duplicates of a tessellated crease meet.
 * - a **silhouette** edge joins a front-facing and a back-facing triangle of one part;
 * - a **crease** edge joins two front-facing triangles whose normals differ by more than the crease angle (30°, the angle of the model's feature edges), except inside the skin of a loft, whose twisted cells fold there without being an edge;
 * - a **boundary** edge belongs to one front-facing triangle only (an open surface);
 * - a **join** is the intersection of a triangle of one part with a triangle of another, kept when at least one of them is front-facing; coplanar overlaps have no curve.
 */
import * as portable from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 🧵️ A candidate 3D line segment in view space and what it belongs to: `part` is the owner (for a join the first part) and `other` the second part of a join; `triangles` the triangles it lies in, which never hide it. */
export type Candidate = { readonly a: readonly [number, number, number]; readonly b: readonly [number, number, number]; readonly kind: "silhouette" | "crease" | "boundary" | "join"; readonly part: number; readonly other: number; readonly triangles: readonly number[] };

/** 📐️ The crease angle in radians above which two front-facing neighbours form an edge. */
export const CREASE_RAD = Math.PI / 6;

const WELD = 1e-7;

type Frame = { readonly vertices: Float64Array; readonly indices: Uint32Array; readonly part: Uint32Array };

const normalOf = (f: Frame, t: number): [number, number, number] => {
  const v = f.vertices;
  const a = f.indices[3 * t]! * 3, b = f.indices[3 * t + 1]! * 3, c = f.indices[3 * t + 2]! * 3;
  const ux = v[b]! - v[a]!, uy = v[b + 1]! - v[a + 1]!, uz = v[b + 2]! - v[a + 2]!, wx = v[c]! - v[a]!, wy = v[c + 1]! - v[a + 1]!, wz = v[c + 2]! - v[a + 2]!;
  return [uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx];
};

const pointOf = (f: Frame, vertex: number): [number, number, number] => [f.vertices[3 * vertex]!, f.vertices[3 * vertex + 1]!, f.vertices[3 * vertex + 2]!];

/** 🪡️ The silhouette, crease and boundary edges of one part, given by its triangles in ascending order: vertices are welded in typed tables that last only for the call. */
export function partEdges(f: Frame, part: number, triangles: readonly number[], smooth = false): Candidate[] {
  const corners = 3 * triangles.length;
  let size = 16;
  while (size < 2 * corners) size *= 2;
  const mask = size - 1;
  const slots = new Int32Array(size);
  const cells = new Float64Array(3 * size);
  const ids = new Int32Array(size);
  const vertexOf: number[] = [];
  const canon = (vertex: number): number => {
    const x = Math.round(f.vertices[3 * vertex]! / WELD), y = Math.round(f.vertices[3 * vertex + 1]! / WELD), z = Math.round(f.vertices[3 * vertex + 2]! / WELD);
    let at = (Math.imul(x | 0, 0x9e3779b1) ^ Math.imul(y | 0, 0x85ebca6b) ^ Math.imul(z | 0, 0xc2b2ae35) ^ (Math.imul((x + y + z) | 0, 0x27d4eb2f) >>> 13)) & mask;
    while (slots[at] !== 0) {
      if (cells[3 * at] === x && cells[3 * at + 1] === y && cells[3 * at + 2] === z) return ids[at]!;
      at = (at + 1) & mask;
    }
    slots[at] = 1;
    cells[3 * at] = x;
    cells[3 * at + 1] = y;
    cells[3 * at + 2] = z;
    ids[at] = vertexOf.length;
    vertexOf.push(vertex);
    return ids[at]!;
  };
  const normals = new Float64Array(3 * triangles.length);
  const front = new Uint8Array(triangles.length);
  const edges = new Map<number, number>();
  const ends = new Int32Array(2 * corners);
  const faces = new Int32Array(4 * corners);
  const shared = new Uint8Array(corners);
  let count = 0;
  for (let i = 0; i < triangles.length; i++) {
    const t = triangles[i]!;
    const nrm = normalOf(f, t);
    const length = portable.hypot(...nrm);
    if (length < 1e-18) continue;
    normals.set(nrm, 3 * i);
    front[i] = nrm[2] > 1e-9 * length ? 1 : 0;
    const corner = [canon(f.indices[3 * t]!), canon(f.indices[3 * t + 1]!), canon(f.indices[3 * t + 2]!)];
    for (let e = 0; e < 3; e++) {
      const a = corner[e]!, b = corner[(e + 1) % 3]!;
      if (a === b) continue;
      const key = a < b ? a * size + b : b * size + a;
      const entry = edges.get(key);
      if (entry === undefined) {
        edges.set(key, count);
        ends[2 * count] = a;
        ends[2 * count + 1] = b;
        faces[4 * count] = i;
        shared[count++] = 1;
      } else if (shared[entry]! < 4) faces[4 * entry + shared[entry]!++] = i;
    }
  }
  const out: Candidate[] = [];
  const cosCrease = portable.cos(CREASE_RAD);
  for (let entry = 0; entry < count; entry++) {
    const first = faces[4 * entry]!;
    let kind: Candidate["kind"] | null = null;
    if (shared[entry] === 1) kind = front[first] === 1 ? "boundary" : null;
    else {
      const second = faces[4 * entry + 1]!;
      if (front[first] !== front[second]) kind = "silhouette";
      else if (front[first] === 1) {
        const n1 = normals.subarray(3 * first, 3 * first + 3), n2 = normals.subarray(3 * second, 3 * second + 3);
        const cos = (n1[0]! * n2[0]! + n1[1]! * n2[1]! + n1[2]! * n2[2]!) / (portable.hypot(n1[0]!, n1[1]!, n1[2]!) * portable.hypot(n2[0]!, n2[1]!, n2[2]!));
        if (cos < cosCrease && !(smooth && welded(f, triangles[first]!, triangles[second]!))) kind = "crease";
      }
    }
    if (kind === null) continue;
    const local: number[] = [];
    for (let k = 0; k < shared[entry]!; k++) local.push(triangles[faces[4 * entry + k]!]!);
    out.push({ a: pointOf(f, vertexOf[ends[2 * entry]!]!), b: pointOf(f, vertexOf[ends[2 * entry + 1]!]!), kind, part, other: part, triangles: local });
  }
  return out.sort(alongEdges);
}

/** 🪡️ Whether two triangles share two vertices of the mesh itself, not merely two positions: the tessellator splits a vertex where a surface has a hard edge. */
const welded = (f: Frame, p: number, q: number): boolean => [0, 1, 2].filter((i) => [0, 1, 2].some((j) => f.indices[3 * p + i] === f.indices[3 * q + j])).length > 1;

const alongEdges = (p: Candidate, q: Candidate): number => p.triangles[0]! - q.triangles[0]! || p.a[0] - q.a[0] || p.a[1] - q.a[1] || p.a[2] - q.a[2];

/** 🗂️ The triangles of every part that `include` selects, in ascending order. */
export function trianglesOf(f: Frame, include: (part: number) => boolean): Map<number, number[]> {
  const out = new Map<number, number[]>();
  for (let t = 0; t < f.indices.length / 3; t++) {
    const part = f.part[t]!;
    const list = out.get(part);
    if (list !== undefined) list.push(t);
    else if (include(part)) out.set(part, [t]);
  }
  return out;
}

/** 🦄 The silhouette, crease and boundary edges of the soup, in order of triangle index. `include(part)` selects the parts that draw lines. */
export function edgesOf(f: Frame, include: (part: number) => boolean): Candidate[] {
  return [...trianglesOf(f, include)].flatMap(([part, triangles]) => partEdges(f, part, triangles)).sort(alongEdges);
}

const NORMAL_QUANTUM = 1e-4;
const PLANE_QUANTUM_M = 1e-4;
const SIDE_M = 2e-5;
const REACH_M = 2e-4;

/** 🤝️ For a candidate line, the stretches `[t0, t1]` of it with one surface on both sides: front-facing triangles of one `keyOf` in one plane continue across the line, whichever solids they belong to. `keyOf(part)` is `null` for a part that joins nothing. */
export function seamsOf(f: Frame, keyOf: (part: number) => string | null): (candidate: Candidate) => readonly (readonly [number, number])[] {
  const triangles = f.indices.length / 3;
  let size = 1024;
  while (size < triangles) size *= 2;
  size *= 2;
  const slots = new Int32Array(size);
  const planeOf = new Int32Array(triangles);
  const after = new Int32Array(triangles);
  const normals = new Float64Array(3 * triangles);
  const cells: number[] = [];
  const heads: number[] = [];
  const tails: number[] = [];
  const keys = new Map<string, number>();
  const idOf = (key: number, x: number, y: number, z: number, d: number): number => {
    let at = (Math.imul(x | 0, 0x9e3779b1) ^ Math.imul(y | 0, 0x85ebca6b) ^ Math.imul(z | 0, 0xc2b2ae35) ^ Math.imul(d | 0, 0x27d4eb2f) ^ (Math.imul(key, 0x165667b1) >>> 7)) & (size - 1);
    for (let found = slots[at]!; found !== 0; found = slots[at]!) {
      const c = 5 * (found - 1);
      if (cells[c] === key && cells[c + 1] === x && cells[c + 2] === y && cells[c + 3] === z && cells[c + 4] === d) return found - 1;
      at = (at + 1) & (size - 1);
    }
    cells.push(key, x, y, z, d);
    heads.push(-1);
    tails.push(-1);
    slots[at] = heads.length;
    return heads.length - 1;
  };
  for (let t = 0; t < triangles; t++) {
    const key = keyOf(f.part[t]!);
    if (key === null) continue;
    const n = normalOf(f, t);
    const length = portable.hypot(...n);
    if (length < 1e-18 || n[2] <= 1e-9 * length) continue;
    const x = n[0] / length, y = n[1] / length, z = n[2] / length;
    const a = pointOf(f, f.indices[3 * t]!);
    const surface = keys.get(key) ?? keys.set(key, keys.size).get(key)!;
    const id = idOf(surface, Math.round(x / NORMAL_QUANTUM), Math.round(y / NORMAL_QUANTUM), Math.round(z / NORMAL_QUANTUM), Math.round((x * a[0] + y * a[1] + z * a[2]) / PLANE_QUANTUM_M));
    normals[3 * t] = x;
    normals[3 * t + 1] = y;
    normals[3 * t + 2] = z;
    planeOf[t] = id + 1;
    after[t] = -1;
    if (heads[id] === -1) heads[id] = t;
    else after[tails[id]!] = t;
    tails[id] = t;
  }
  const reaches = (face: number, p: V, d: V): boolean => {
    for (let axis = 0; axis < 3; axis++) {
      const a = f.vertices[3 * f.indices[3 * face]! + axis]!, b = f.vertices[3 * f.indices[3 * face + 1]! + axis]!, c = f.vertices[3 * f.indices[3 * face + 2]! + axis]!;
      const from = p[axis]!, to = from + d[axis]!;
      if (Math.min(a, b, c) > Math.max(from, to) + REACH_M || Math.max(a, b, c) < Math.min(from, to) - REACH_M) return false;
    }
    return true;
  };
  const clip = (plane: number, n: V, p: V, d: V): [number, number][] => {
    const out: [number, number][] = [];
    for (let face = heads[plane]!; face !== -1; face = after[face]!) {
      if (!reaches(face, p, d)) continue;
      let t0 = 0, t1 = 1;
      const corners = [pointOf(f, f.indices[3 * face]!), pointOf(f, f.indices[3 * face + 1]!), pointOf(f, f.indices[3 * face + 2]!)];
      for (let k = 0; k < 3 && t0 < t1; k++) {
        const u = corners[k] as V;
        const inward = cross(n, sub(corners[(k + 1) % 3] as V, u));
        const scale = portable.hypot(...inward) || 1;
        const at = dot(inward, sub(p, u)) / scale;
        const rate = dot(inward, d) / scale;
        if (Math.abs(rate) < 1e-12) {
          if (at < -1e-9) t1 = 0;
          continue;
        }
        const t = -at / rate;
        if (rate > 0) t0 = Math.max(t0, t);
        else t1 = Math.min(t1, t);
      }
      if (t1 - t0 > 1e-9) out.push([t0, t1]);
    }
    out.sort((x, y) => x[0] - y[0]);
    const merged: [number, number][] = [];
    for (const [t0, t1] of out) {
      const last = merged[merged.length - 1];
      if (last !== undefined && t0 <= last[1] + 1e-6) last[1] = Math.max(last[1], t1);
      else merged.push([t0, t1]);
    }
    return merged;
  };
  return (candidate) => {
    const done: number[] = [];
    const out: [number, number][] = [];
    for (const t of candidate.triangles) {
      const plane = planeOf[t]! - 1;
      if (plane < 0 || done.includes(plane)) continue;
      done.push(plane);
      const normal: V = [normals[3 * t]!, normals[3 * t + 1]!, normals[3 * t + 2]!];
      const d = sub(candidate.b as V, candidate.a as V);
      const side = cross(normal, d);
      const length = portable.hypot(...side);
      if (length < 1e-12) continue;
      const step = SIDE_M / length;
      const near = clip(plane, normal, [candidate.a[0] + side[0] * step, candidate.a[1] + side[1] * step, candidate.a[2] + side[2] * step], d);
      if (near.length === 0) continue;
      const far = clip(plane, normal, [candidate.a[0] - side[0] * step, candidate.a[1] - side[1] * step, candidate.a[2] - side[2] * step], d);
      for (const [a0, a1] of near) for (const [b0, b1] of far) if (Math.min(a1, b1) - Math.max(a0, b0) > 1e-9) out.push([Math.max(a0, b0), Math.min(a1, b1)]);
    }
    return out;
  };
}

/** ➖️ The intervals of `[t0, t1]` lists left after removing the `holes`. */
export function subtractIntervals(intervals: readonly (readonly [number, number])[], holes: readonly (readonly [number, number])[]): [number, number][] {
  let out = intervals.map(([t0, t1]): [number, number] => [t0, t1]);
  for (const [h0, h1] of holes) out = out.flatMap(([t0, t1]): [number, number][] => (h1 <= t0 || h0 >= t1 ? [[t0, t1]] : [...(h0 - t0 > 1e-6 ? [[t0, h0] as [number, number]] : []), ...(t1 - h1 > 1e-6 ? [[h1, t1] as [number, number]] : [])]));
  return out;
}

/** 🔀️ Finds the interpenetration curves pair by pair: `from(i)` lists the later parts whose box touches that of part `i`, `between(i, j)` their segments in order of their triangles. */
export function joinFinder(f: Frame, include: (part: number) => boolean, partCount: number): { readonly from: (i: number) => number[]; readonly between: (i: number, j: number) => Candidate[] } {
  const n = f.indices.length / 3;
  const boxes = new Float64Array(6 * partCount);
  for (let p = 0; p < partCount; p++) boxes.set([Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity], 6 * p);
  const triangles = trianglesOf(f, include);
  const tbox = new Float64Array(6 * n);
  const front = new Uint8Array(n);
  for (const [part, list] of triangles) for (const t of list) {
    const nrm = normalOf(f, t);
    front[t] = nrm[2] > 1e-9 * portable.hypot(...nrm) ? 1 : 0;
    for (let d = 0; d < 3; d++) {
      const p = f.vertices[3 * f.indices[3 * t]! + d]!, q = f.vertices[3 * f.indices[3 * t + 1]! + d]!, r = f.vertices[3 * f.indices[3 * t + 2]! + d]!;
      tbox[6 * t + d] = Math.min(p, q, r);
      tbox[6 * t + 3 + d] = Math.max(p, q, r);
      boxes[6 * part + d] = Math.min(boxes[6 * part + d]!, tbox[6 * t + d]!);
      boxes[6 * part + 3 + d] = Math.max(boxes[6 * part + 3 + d]!, tbox[6 * t + 3 + d]!);
    }
  }
  type Run = { readonly list: Int32Array; readonly from: Float64Array; readonly widest: number };
  const runs: Map<number, Run>[] = [new Map(), new Map(), new Map()];
  const sorted = (j: number, axis: number): Run => {
    const known = runs[axis]!.get(j);
    if (known !== undefined) return known;
    const list = Int32Array.from(triangles.get(j)!).sort((p, q) => tbox[6 * p + axis]! - tbox[6 * q + axis]! || p - q);
    const from = new Float64Array(list.length);
    let widest = 0;
    for (let k = 0; k < list.length; k++) {
      const t = list[k]!;
      from[k] = tbox[6 * t + axis]!;
      widest = Math.max(widest, tbox[6 * t + 3 + axis]! - from[k]!);
    }
    const made = { list, from, widest };
    runs[axis]!.set(j, made);
    return made;
  };
  const startOf = (values: readonly number[], value: number): number => {
    let from = 0, to = values.length;
    while (from < to) {
      const mid = (from + to) >> 1;
      if (values[mid]! < value) from = mid + 1;
      else to = mid;
    }
    return from;
  };
  const eps = 1e-9;
  const lo = [0, 0, 0], hi = [0, 0, 0];
  const overlap = (i: number, j: number): boolean => {
    for (let d = 0; d < 3; d++) {
      lo[d] = Math.max(boxes[6 * i + d]!, boxes[6 * j + d]!) - eps;
      hi[d] = Math.min(boxes[6 * i + 3 + d]!, boxes[6 * j + 3 + d]!) + eps;
      if (lo[d]! > hi[d]!) return false;
    }
    return true;
  };
  const inside = (t: number): boolean => tbox[6 * t]! <= hi[0]! && tbox[6 * t + 3]! >= lo[0]! && tbox[6 * t + 1]! <= hi[1]! && tbox[6 * t + 4]! >= lo[1]! && tbox[6 * t + 2]! <= hi[2]! && tbox[6 * t + 5]! >= lo[2]!;
  const bs: number[] = [];
  const starts: number[] = [];
  const found: { readonly b: number; readonly segment: [V, V] }[] = [];
  const crossing = crossingOf(f);
  return {
    from: (i) => {
      const out: number[] = [];
      if (triangles.has(i)) for (let j = i + 1; j < partCount; j++) if (triangles.has(j) && overlap(i, j)) out.push(j);
      return out;
    },
    between: (i, j) => {
      const out: Candidate[] = [];
      if (!overlap(i, j)) return out;
      let near = false;
      let axis = 0, widest = 0;
      for (const a of triangles.get(i)!) {
        if (!inside(a)) continue;
        if (!near) {
          near = true;
          let spread = -1;
          for (let d = 0; d < 3; d++) {
            const run = sorted(j, d);
            const narrow = (hi[d]! - lo[d]!) / (run.widest + eps);
            if (narrow > spread) {
              spread = narrow;
              axis = d;
              widest = run.widest;
            }
          }
          bs.length = 0;
          starts.length = 0;
          for (const t of sorted(j, axis).list) if (inside(t)) {
            bs.push(t);
            starts.push(tbox[6 * t + axis]!);
          }
        }
        const first = startOf(starts, tbox[6 * a + axis]! - widest - 2 * eps);
        const end = startOf(starts, tbox[6 * a + 3 + axis]! + eps);
        found.length = 0;
        for (let k = first; k < end; k++) {
          const b = bs[k]!;
          if (tbox[6 * b + 3]! < tbox[6 * a]! - eps) continue;
          if (tbox[6 * b + 1]! > tbox[6 * a + 4]! + eps || tbox[6 * b + 4]! < tbox[6 * a + 1]! - eps || tbox[6 * b + 2]! > tbox[6 * a + 5]! + eps || tbox[6 * b + 5]! < tbox[6 * a + 2]! - eps) continue;
          if (front[a] === 0 && front[b] === 0) continue;
          const segment = crossing(a, b);
          if (segment !== null) found.push({ b, segment });
        }
        if (found.length > 1) found.sort((p, q) => p.b - q.b);
        for (const { b, segment } of found) out.push({ a: segment[0], b: segment[1], kind: "join", part: i, other: j, triangles: [a, b] });
      }
      return out;
    },
  };
}

/** 🔀️ The interpenetration curves of different parts as segments in view space, at least one of the two triangles front-facing. `include(part)` selects the parts that draw lines. */
export function joinsOf(f: Frame, include: (part: number) => boolean, partCount: number): Candidate[] {
  const finder = joinFinder(f, include, partCount);
  const out: Candidate[] = [];
  for (let i = 0; i < partCount; i++) for (const j of finder.from(i)) for (const candidate of finder.between(i, j)) out.push(candidate);
  return out;
}

type V = [number, number, number];

const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V, b: V): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** ✂️ Finds where a triangle `b` crosses the plane of a triangle `a`, clipped to `a`: a segment, or `null` when they do not cross in one (disjoint, touching in a point, coplanar). The plane and the edge normals of every `a` are computed once, and a pair that does not cross costs no allocation. */
function crossingOf(f: Frame): (a: number, b: number) => [V, V] | null {
  const n = f.indices.length / 3;
  const planes = new Float64Array(4 * n);
  const known = new Uint8Array(n);
  const inward = new Float64Array(12);
  const d = new Float64Array(3);
  const points = new Float64Array(18);
  const v = f.vertices;
  let inwardOf = -1;
  return (a, b) => {
    const i = f.indices[3 * a]! * 3;
    const ax = v[i]!, ay = v[i + 1]!, az = v[i + 2]!;
    if (known[a] === 0) {
      known[a] = 1;
      const j = f.indices[3 * a + 1]! * 3, k = f.indices[3 * a + 2]! * 3;
      const ux = v[j]! - ax, uy = v[j + 1]! - ay, uz = v[j + 2]! - az, wx = v[k]! - ax, wy = v[k + 1]! - ay, wz = v[k + 2]! - az;
      const x = uy * wz - uz * wy, y = uz * wx - ux * wz, z = ux * wy - uy * wx;
      planes[4 * a] = x;
      planes[4 * a + 1] = y;
      planes[4 * a + 2] = z;
      planes[4 * a + 3] = portable.hypot(x, y, z);
    }
    const nx = planes[4 * a]!, ny = planes[4 * a + 1]!, nz = planes[4 * a + 2]!, length = planes[4 * a + 3]!;
    if (length < 1e-18) return null;
    const eps = 1e-9;
    let on = 0, above = 0, below = 0;
    for (let c = 0; c < 3; c++) {
      const p = f.indices[3 * b + c]! * 3;
      const x = (nx * (v[p]! - ax) + ny * (v[p + 1]! - ay) + nz * (v[p + 2]! - az)) / length;
      d[c] = x;
      if (Math.abs(x) <= eps) on++;
      if (x > eps) above++;
      if (x < -eps) below++;
    }
    if (on === 3 || above === 3 || below === 3) return null;
    let count = 0;
    for (let k = 0; k < 3; k++) {
      const p = f.indices[3 * b + k]! * 3, q = f.indices[3 * b + ((k + 1) % 3)]! * 3, dp = d[k]!, dq = d[(k + 1) % 3]!;
      if (Math.abs(dp) <= eps) {
        for (let c = 0; c < 3; c++) points[3 * count + c] = v[p + c]!;
        count++;
      }
      if ((dp > eps && dq < -eps) || (dp < -eps && dq > eps)) {
        const t = dp / (dp - dq);
        for (let c = 0; c < 3; c++) points[3 * count + c] = v[p + c]! + (v[q + c]! - v[p + c]!) * t;
        count++;
      }
    }
    if (count < 2) return null;
    let first = 0, second = 1;
    if (count > 2) {
      let best = -1;
      for (let x = 0; x < count; x++) for (let y = x + 1; y < count; y++) {
        const span = portable.hypot(points[3 * x]! - points[3 * y]!, points[3 * x + 1]! - points[3 * y + 1]!, points[3 * x + 2]! - points[3 * y + 2]!);
        if (span > best) {
          best = span;
          first = x;
          second = y;
        }
      }
    }
    if (inwardOf !== a) {
      inwardOf = a;
      for (let k = 0; k < 3; k++) {
        const p = f.indices[3 * a + k]! * 3, q = f.indices[3 * a + ((k + 1) % 3)]! * 3;
        const ex = v[q]! - v[p]!, ey = v[q + 1]! - v[p + 1]!, ez = v[q + 2]! - v[p + 2]!;
        const x = ny * ez - nz * ey, y = nz * ex - nx * ez, z = nx * ey - ny * ex;
        inward[4 * k] = x;
        inward[4 * k + 1] = y;
        inward[4 * k + 2] = z;
        inward[4 * k + 3] = portable.hypot(x, y, z) || 1;
      }
    }
    const px = points[3 * first]!, py = points[3 * first + 1]!, pz = points[3 * first + 2]!;
    const dx = points[3 * second]! - px, dy = points[3 * second + 1]! - py, dz = points[3 * second + 2]! - pz;
    let t0 = 0, t1 = 1;
    for (let k = 0; k < 3 && t0 < t1; k++) {
      const p = f.indices[3 * a + k]! * 3;
      const mx = inward[4 * k]!, my = inward[4 * k + 1]!, mz = inward[4 * k + 2]!, scale = inward[4 * k + 3]!;
      const v0 = (mx * (px - v[p]!) + my * (py - v[p + 1]!) + mz * (pz - v[p + 2]!)) / scale;
      const rate = (mx * dx + my * dy + mz * dz) / scale;
      if (Math.abs(rate) < 1e-18) {
        if (v0 < -1e-12) return null;
        continue;
      }
      const t = -v0 / rate;
      if (rate > 0) t0 = Math.max(t0, t);
      else t1 = Math.min(t1, t);
    }
    if (!(t1 - t0 > 1e-9)) return null;
    return [[px + dx * t0, py + dy * t0, pz + dz * t0], [px + dx * t1, py + dy * t1, pz + dz * t1]];
  };
}
