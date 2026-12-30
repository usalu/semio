/** 🔺️ Polygon union without a runtime dependency: the boundary of the union of simple polygons as closed rings (outer rings counter-clockwise, holes clockwise). The edges of all polygons are first made an arrangement, in which segments meet only in shared nodes that are clearly apart from each other and from every other segment ({@link arrange}); on it every orientation decision is far above rounding, so the faces, the coverage of every face and the boundary follow by topology alone.
 *
 * THE REFERENCE is shapely `unary_union` (see `🧪️tests/🔺️polygon-union/🐍️.py`).
 *
 * @see ../🔗️contracts/🟦️.ts — `Point`
 * @see https://doi.org/10.1016/j.comgeo.2001.11.003 — iterated snap rounding (Halperin and Packer)
 */
import type { Point } from "../🔗️contracts/🟦️.ts";
import * as portable from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

const THIN_M = 1e-6;

/** 🔬️ The resolution of the union: a tenth of a micrometre, far above the rounding of a coordinate of some metres and far below anything a drawing shows. */
const SAME_M = 1e-7;

/** 🧮️ The edge of the square cells the nodes are looked up in: at least {@link SAME_M}, and large enough that a cell index stays a small integer. */
const CELL_M = 1e-6;

/** ⚖️ How far (relative) a squared length may lie from a squared limit before the squares alone decide the comparison: far above the rounding of a square, so only a tie within it needs the correctly rounded length. */
const TIE = 1e-9;

/** 📏️ Whether the vector is at most as long as the limit, decided as `portable.hypot(dx, dy) <= limit` decides it: by the squares, and by the rounded length within {@link TIE} of the limit. */
const within = (dx: number, dy: number, limit: number): boolean => {
  const square = dx * dx + dy * dy;
  const bound = limit * limit;
  return square < bound * (1 - TIE) ? true : square > bound * (1 + TIE) ? false : portable.hypot(dx, dy) <= limit;
};

function area(ring: readonly Point[]): number {
  let sum = 0;
  for (let i = 0; i < ring.length; i++) {
    const p = ring[i]!;
    const q = ring[i + 1 === ring.length ? 0 : i + 1]!;
    sum += p.x * q.y - q.x * p.y;
  }
  return sum / 2;
}

/** 📐️ The signed area of a ring (counter-clockwise positive). */
export const ringArea = area;

const perimeter = (ring: readonly Point[], length: (dx: number, dy: number) => number): number => {
  let sum = 0;
  for (let i = 0; i < ring.length; i++) {
    const p = ring[i]!;
    const q = ring[i + 1 === ring.length ? 0 : i + 1]!;
    sum += length(p.x - q.x, p.y - q.y);
  }
  return sum;
};

/** 🪡️ Whether a ring has an area that survives the resolution of the chaining (nodes closer than {@link SAME_M} are one node): a mean width `2 · area / perimeter` of at least a micrometre; a sliver of a few tens of nanometres (the stroke of a segment whose radius is zero) has no boundary the union could keep apart. */
const solid = (ring: readonly Point[]): boolean => {
  const twice = 2 * Math.abs(area(ring));
  if (!(twice > 0)) return false;
  const width = twice / perimeter(ring, (dx, dy) => Math.sqrt(dx * dx + dy * dy));
  return width > THIN_M * (1 + TIE) ? true : width < THIN_M * (1 - TIE) ? false : twice / perimeter(ring, portable.hypot) >= THIN_M;
};

/** 🗂️ Intervals sorted into equal bins along one axis, each interval listed in every bin it reaches, in ascending order: the intervals of the bin of a value are all that contain the value. */
type Bins = { readonly first: number; readonly per: number; readonly last: number; readonly start: Int32Array; readonly items: Int32Array };

const binAt = (bins: Bins, value: number): number => {
  const at = Math.floor((value - bins.first) / bins.per);
  return at > 0 ? (at < bins.last ? at : bins.last) : 0;
};

function binsOf(lo: Float64Array, hi: Float64Array): Bins {
  const count = lo.length;
  let least = Infinity;
  let most = -Infinity;
  for (let i = 0; i < count; i++) {
    if (lo[i]! < least) least = lo[i]!;
    if (hi[i]! > most) most = hi[i]!;
  }
  const total = most > least ? Math.max(1, Math.min(512, count >> 2)) : 1;
  const bins = { first: least, per: most > least ? (most - least) / total : 1, last: total - 1 };
  const start = new Int32Array(total + 1);
  const shell: Bins = { ...bins, start, items: start };
  for (let i = 0; i < count; i++) for (let bin = binAt(shell, lo[i]!), to = binAt(shell, hi[i]!); bin <= to; bin++) start[bin + 1]!++;
  for (let bin = 0; bin < total; bin++) start[bin + 1]! += start[bin]!;
  const items = new Int32Array(start[total]!);
  const fill = start.slice(0, total);
  for (let i = 0; i < count; i++) for (let bin = binAt(shell, lo[i]!), to = binAt(shell, hi[i]!); bin <= to; bin++) items[fill[bin]!++] = i;
  return { ...bins, start, items };
}

/** ✂️ Removes the vertices that lie on the straight line of their kept predecessor and their successor (within a nanometre) and do not turn back; a run of closely spaced vertices on a curve is measured against the last kept vertex, so it is never collapsed into its chord. */
const dropCollinear = (rings: readonly (readonly Point[])[]): Point[][] =>
  rings.map((ring) => {
    const straight = (a: Point, p: Point, b: Point): boolean => {
      if (!((p.x - a.x) * (b.x - p.x) + (p.y - a.y) * (b.y - p.y) >= 0)) return false;
      const cross = Math.abs((p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x));
      const off = cross / Math.sqrt((b.x - a.x) * (b.x - a.x) + (b.y - a.y) * (b.y - a.y));
      if (off > 1e-9 * (1 + TIE) && off < Infinity) return false;
      const length = portable.hypot(b.x - a.x, b.y - a.y);
      return length > 0 && cross / length < 1e-9;
    };
    const kept: Point[] = [];
    ring.forEach((p, i) => {
      const before = kept.length > 0 ? kept[kept.length - 1]! : ring[ring.length - 1]!;
      if (!straight(before, p, i + 1 < ring.length ? ring[i + 1]! : (kept[0] ?? ring[0]!))) kept.push(p);
    });
    while (kept.length > 3 && straight(kept[kept.length - 1]!, kept[0]!, kept[1]!)) kept.shift();
    return kept;
  });

/** 🚫️ Thrown when the union of polygons that do have area cannot be built: the caller gets a named error, never an empty result. */
export class PolygonUnionError extends Error {
  readonly polygons: number;
  readonly input: readonly (readonly Point[])[];

  constructor(polygons: number, detail: string, input: readonly (readonly Point[])[] = []) {
    super(`the union of ${polygons} polygon(s) with area cannot be built: ${detail}`);
    this.name = "PolygonUnionError";
    this.polygons = polygons;
    this.input = input;
  }
}

/** 🕸️ The arrangement of the edges of rings: nodes, and directed segments from node to node that carry the ring they come from, in ring order. */
type Arrangement = { readonly x: number[]; readonly y: number[]; readonly from: number[]; readonly to: number[]; readonly owner: number[] };

/** 🔁️ How often {@link arrange} may cut again before it gives up: a cut can bring a segment within reach of a further node, which ends after a few rounds for any input. */
const ROUNDS = 64;

/** 🧲️ Iterated snap rounding of the edges of rings. Points within {@link SAME_M} of an earlier node are that node; a segment that passes within half of it of a node is led through the node; two segments that cross are both cut at the node of their crossing; and so on until nothing changes. In the result segments meet in nodes only, nodes lie at least {@link SAME_M} apart and at least half of it from every segment that does not end in them, so collinear, overlapping, touching and nearly touching edges are ordinary shared or separate segments. No point of an edge moves farther than the resolution of the union. */
function arrange(rings: readonly (readonly Point[])[]): Arrangement | undefined {
  const x: number[] = [];
  const y: number[] = [];
  const grid = new Map<number, Map<number, number[]>>();
  const nodeAt = (px: number, py: number): number => {
    const column = Math.floor(px / CELL_M);
    const row = Math.floor(py / CELL_M);
    let best = -1;
    let least = SAME_M * SAME_M;
    for (let i = column - 1; i <= column + 1; i++) {
      const cells = grid.get(i);
      if (cells === undefined) continue;
      for (let j = row - 1; j <= row + 1; j++)
        for (const id of cells.get(j) ?? []) {
          const square = (x[id]! - px) * (x[id]! - px) + (y[id]! - py) * (y[id]! - py);
          if (square < least) [best, least] = [id, square];
        }
    }
    if (best >= 0) return best;
    let cells = grid.get(column);
    if (cells === undefined) grid.set(column, (cells = new Map()));
    const ids = cells.get(row);
    if (ids === undefined) cells.set(row, [x.length]);
    else ids.push(x.length);
    x.push(px);
    y.push(py);
    return x.length - 1;
  };
  let from: number[] = [];
  let to: number[] = [];
  let owner: number[] = [];
  rings.forEach((ring, index) => {
    const ids = ring.map((p) => nodeAt(p.x, p.y));
    ids.forEach((id, i) => {
      const next = ids[i + 1 === ids.length ? 0 : i + 1]!;
      if (id === next) return;
      from.push(id);
      to.push(next);
      owner.push(index);
    });
  });
  let fresh = new Uint8Array(from.length).fill(1);
  const clear = (SAME_M * SAME_M) / 4;
  for (let round = 0; round < ROUNDS; round++) {
    const count = from.length;
    const loX = Float64Array.from(from, (a, i) => Math.min(x[a]!, x[to[i]!]!));
    const hiX = Float64Array.from(from, (a, i) => Math.max(x[a]!, x[to[i]!]!));
    const loY = Float64Array.from(from, (a, i) => Math.min(y[a]!, y[to[i]!]!));
    const hiY = Float64Array.from(from, (a, i) => Math.max(y[a]!, y[to[i]!]!));
    let spanX = 0;
    let spanY = 0;
    let [minX, maxX, minY, maxY] = [Infinity, -Infinity, Infinity, -Infinity];
    for (let i = 0; i < count; i++) {
      spanX += hiX[i]! - loX[i]!;
      spanY += hiY[i]! - loY[i]!;
      if (loX[i]! < minX) minX = loX[i]!;
      if (hiX[i]! > maxX) maxX = hiX[i]!;
      if (loY[i]! < minY) minY = loY[i]!;
      if (hiY[i]! > maxY) maxY = hiY[i]!;
    }
    const upright = spanX * (maxY - minY) > spanY * (maxX - minX);
    const [lo, hi, low, high] = upright ? [loY, hiY, loX, hiX] : [loX, hiX, loY, hiY];
    const order = Int32Array.from({ length: count }, (_, i) => i).sort((p, q) => lo[p]! - lo[q]!);
    const cuts: ([number, number][] | undefined)[] = new Array(count);
    let cut = false;
    const lead = (segment: number, node: number): boolean => {
      const a = from[segment]!;
      const b = to[segment]!;
      if (node === a || node === b) return false;
      const ex = x[b]! - x[a]!;
      const ey = y[b]! - y[a]!;
      (cuts[segment] ??= []).push([((x[node]! - x[a]!) * ex + (y[node]! - y[a]!) * ey) / (ex * ex + ey * ey), node]);
      return (cut = true);
    };
    const passes = (segment: number, node: number): boolean => {
      const a = from[segment]!;
      const b = to[segment]!;
      if (node === a || node === b) return false;
      const ex = x[b]! - x[a]!;
      const ey = y[b]! - y[a]!;
      const px = x[node]! - x[a]!;
      const py = y[node]! - y[a]!;
      const along = px * ex + py * ey;
      const length2 = ex * ex + ey * ey;
      const across = px * ey - py * ex;
      return along > 0 && along < length2 && across * across < clear * length2 && lead(segment, node);
    };
    const side = (a: number, b: number, c: number): number => (x[b]! - x[a]!) * (y[c]! - y[a]!) - (y[b]! - y[a]!) * (x[c]! - x[a]!);
    for (let s = 0; s < count; s++) {
      const i = order[s]!;
      const reach = hi[i]! + SAME_M;
      const least = low[i]! - SAME_M;
      const most = high[i]! + SAME_M;
      for (let r = s + 1; r < count; r++) {
        const j = order[r]!;
        if (lo[j]! > reach) break;
        if (low[j]! > most || high[j]! < least || (fresh[i] === 0 && fresh[j] === 0)) continue;
        const a = from[i]!;
        const b = to[i]!;
        const c = from[j]!;
        const d = to[j]!;
        const first = passes(i, c);
        const second = passes(i, d);
        const third = passes(j, a);
        const fourth = passes(j, b);
        if (first || second || third || fourth || a === c || a === d || b === c || b === d) continue;
        const atA = side(c, d, a);
        const atB = side(c, d, b);
        if (!(atA * atB < 0 && side(a, b, c) * side(a, b, d) < 0)) continue;
        const t = atA / (atA - atB);
        const node = nodeAt(x[a]! + (x[b]! - x[a]!) * t, y[a]! + (y[b]! - y[a]!) * t);
        lead(i, node);
        lead(j, node);
      }
    }
    if (!cut) return { x, y, from, to, owner };
    const next: { readonly from: number[]; readonly to: number[]; readonly owner: number[]; readonly fresh: number[] } = { from: [], to: [], owner: [], fresh: [] };
    for (let i = 0; i < count; i++) {
      const list = cuts[i];
      const path = list === undefined ? [from[i]!, to[i]!] : [from[i]!, ...list.sort((p, q) => p[0] - q[0]).map(([, node]) => node), to[i]!];
      for (let k = 0; k + 1 < path.length; k++) {
        if (path[k] === path[k + 1]) continue;
        next.from.push(path[k]!);
        next.to.push(path[k + 1]!);
        next.owner.push(owner[i]!);
        next.fresh.push(list === undefined ? 0 : 1);
      }
    }
    [from, to, owner, fresh] = [next.from, next.to, next.owner, Uint8Array.from(next.fresh)];
  }
  return undefined;
}

/** 🧶️ The boundary of the union on an arrangement, or nothing if it does not close. Coincident segments are one edge that says for every ring how often it runs along it; an edge every ring runs along there and back (a part of an outline without width, such as the drawn end of a rail) separates nothing. The faces are walked along the edges, the coverage of one face of every connected part is its winding numbers in the rest of the arrangement, and from face to neighbouring face it changes by what the edge between them says. The boundary are the edges with a covered face (a nonzero winding number of any ring) on the left and an uncovered one on the right, and both ways every edge that separates nothing and lies outside every covered face, which keeps the lines an outline draws beyond its area (shapely keeps them as line parts of the union); where several meet in a node the ring takes the rightmost. */
function boundaryOf({ x, y, from, to, owner }: Arrangement, rings: number): Point[][] | undefined {
  const tail: number[] = [];
  const weights: Map<number, number>[] = [];
  const known = new Map<number, number>();
  for (let i = 0; i < from.length; i++) {
    const a = from[i]!;
    const b = to[i]!;
    const key = a < b ? a * x.length + b : b * x.length + a;
    let edge = known.get(key);
    if (edge === undefined) {
      known.set(key, (edge = weights.length));
      tail.push(a, b);
      weights.push(new Map());
    }
    const weight = weights[edge]!;
    const total = (weight.get(owner[i]!) ?? 0) + (tail[2 * edge] === a ? 1 : -1);
    if (total === 0) weight.delete(owner[i]!);
    else weight.set(owner[i]!, total);
  }
  const halves = tail.length;
  const out: number[][] = Array.from({ length: x.length }, () => []);
  for (let h = 0; h < halves; h++) out[tail[h]!]!.push(h);
  const at = new Int32Array(halves);
  const upper = (h: number): number => {
    const dy = y[tail[h ^ 1]!]! - y[tail[h]!]!;
    return dy > 0 || (dy === 0 && x[tail[h ^ 1]!]! > x[tail[h]!]!) ? 0 : 1;
  };
  for (const list of out) {
    list.sort((p, q) => upper(p) - upper(q) || (y[tail[p ^ 1]!]! - y[tail[p]!]!) * (x[tail[q ^ 1]!]! - x[tail[q]!]!) - (x[tail[p ^ 1]!]! - x[tail[p]!]!) * (y[tail[q ^ 1]!]! - y[tail[q]!]!));
    list.forEach((h, k) => (at[h] = k));
  }
  const part = Int32Array.from({ length: x.length }, (_, i) => i);
  const root = (i: number): number => {
    while (part[i] !== i) i = part[i] = part[part[i]!]!;
    return i;
  };
  const live = Array.from(weights.keys());
  for (const edge of live) part[root(tail[2 * edge]!)] = root(tail[2 * edge + 1]!);
  const faceOf = new Int32Array(halves).fill(-1);
  const faces: number[][] = [];
  const outer = new Map<number, { face: number; area: number }>();
  for (const edge of live)
    for (const start of [2 * edge, 2 * edge + 1]) {
      if (faceOf[start]! >= 0) continue;
      const walk: number[] = [];
      let twice = 0;
      const origin = tail[start]!;
      for (let h = start; faceOf[h]! < 0; ) {
        faceOf[h] = faces.length;
        walk.push(h);
        const a = tail[h]!;
        const b = tail[h ^ 1]!;
        twice += (x[a]! - x[origin]!) * (y[b]! - y[origin]!) - (x[b]! - x[origin]!) * (y[a]! - y[origin]!);
        const around = out[b]!;
        h = around[(at[h ^ 1]! + around.length - 1) % around.length]!;
      }
      const key = root(origin);
      const least = outer.get(key);
      if (least === undefined || twice < least.area) outer.set(key, { face: faces.length, area: twice });
      faces.push(walk);
    }
  const loY = Float64Array.from(live, (edge) => Math.min(y[tail[2 * edge]!]!, y[tail[2 * edge + 1]!]!));
  const hiY = Float64Array.from(live, (edge) => Math.max(y[tail[2 * edge]!]!, y[tail[2 * edge + 1]!]!));
  const rows = binsOf(loY, hiY);
  const winding = new Int32Array(rings);
  let covering = 0;
  const add = (ring: number, turns: number): void => {
    const before = winding[ring]!;
    winding[ring] = before + turns;
    if (before === 0) covering++;
    else if (before + turns === 0) covering--;
  };
  const cross = (h: number, sign: number): void => weights[h >> 1]!.forEach((turns, ring) => add(ring, (h & 1) === 0 ? -sign * turns : sign * turns));
  const covered = new Uint8Array(faces.length);
  const seen = new Uint8Array(faces.length);
  for (const [key, { face }] of outer) {
    const node = tail[faces[face]![0]!]!;
    const px = x[node]!;
    const py = y[node]!;
    const around: [number, number][] = [];
    const bin = binAt(rows, py);
    for (let n = rows.start[bin]!, end = rows.start[bin + 1]!; n < end; n++) {
      const edge = live[rows.items[n]!]!;
      const a = tail[2 * edge]!;
      const b = tail[2 * edge + 1]!;
      const up = y[a]! <= py && y[b]! > py;
      if ((!up && !(y[b]! <= py && y[a]! > py)) || root(a) === key) continue;
      const left = (x[b]! - x[a]!) * (py - y[a]!) - (y[b]! - y[a]!) * (px - x[a]!);
      if (up ? left > 0 : left < 0) weights[edge]!.forEach((turns, ring) => around.push([ring, up ? turns : -turns]));
    }
    for (const [ring, turns] of around) add(ring, turns);
    const stack: { face: number; next: number; through: number }[] = [{ face, next: 0, through: -1 }];
    seen[face] = 1;
    covered[face] = covering > 0 ? 1 : 0;
    while (stack.length > 0) {
      const top = stack[stack.length - 1]!;
      const walk = faces[top.face]!;
      if (top.next === walk.length) {
        if (top.through >= 0) cross(top.through, -1);
        stack.pop();
        continue;
      }
      const h = walk[top.next++]!;
      const beyond = faceOf[h ^ 1]!;
      if (seen[beyond] === 1) continue;
      seen[beyond] = 1;
      cross(h, 1);
      covered[beyond] = covering > 0 ? 1 : 0;
      stack.push({ face: beyond, next: 0, through: h });
    }
    for (const [ring, turns] of around) add(ring, -turns);
  }
  const bounds = (h: number): boolean => covered[faceOf[h ^ 1]!] === 0 && (covered[faceOf[h]!] === 1 || weights[h >> 1]!.size === 0);
  const used = new Uint8Array(halves);
  const chained: Point[][] = [];
  for (const edge of live)
    for (const start of [2 * edge, 2 * edge + 1]) {
      if (used[start] === 1 || !bounds(start)) continue;
      const ring: Point[] = [];
      let h: number | undefined = start;
      while (h !== undefined && used[h] === 0) {
        used[h] = 1;
        ring.push({ x: x[tail[h]!]!, y: y[tail[h]!]! });
        const around: number[] = out[tail[h ^ 1]!]!;
        const back: number = at[h ^ 1]!;
        let next: number | undefined;
        for (let k = 1; k <= around.length && next === undefined; k++) {
          const candidate = around[(back + k) % around.length]!;
          if (bounds(candidate) && (used[candidate] === 0 || candidate === start)) next = candidate;
        }
        h = next;
        if (h === start) break;
      }
      if (h !== start) return undefined;
      if (ring.length >= 3) chained.push(ring);
    }
  return chained;
}

/** ⚖️ The area of the union computed independently of the arrangement, by vertical slabs over the polygons as given: between two neighbouring abscissae of vertices and crossings no two edges cross, so the covered length of the middle line (nonzero winding of any polygon) times the width is the area of the slab. The edges of a slab stay in their order from the slab before, so sorting them again costs little. */
export function coveredArea(polygons: readonly (readonly Point[])[]): number {
  const edges = polygons.flatMap((ring, owner) =>
    ring.flatMap((a, i) => {
      const b = ring[i + 1 === ring.length ? 0 : i + 1]!;
      return a.x === b.x ? [] : [a.x < b.x ? { a, b, owner, turns: 1 } : { a: b, b: a, owner, turns: -1 }];
    }),
  );
  edges.sort((p, q) => p.a.x - q.a.x);
  const events = polygons.flatMap((ring) => ring.map((p) => p.x));
  edges.forEach(({ a, b }, i) => {
    const [ex, ey] = [b.x - a.x, b.y - a.y];
    for (let j = i + 1; j < edges.length && edges[j]!.a.x < b.x; j++) {
      const { a: c, b: d } = edges[j]!;
      if (Math.min(c.y, d.y) > Math.max(a.y, b.y) || Math.max(c.y, d.y) < Math.min(a.y, b.y)) continue;
      const across = ex * (d.y - c.y) - ey * (d.x - c.x);
      const t = ((c.x - a.x) * (d.y - c.y) - (c.y - a.y) * (d.x - c.x)) / across;
      const u = ((c.x - a.x) * ey - (c.y - a.y) * ex) / across;
      if (t > 0 && t < 1 && u > 0 && u < 1) events.push(a.x + ex * t);
    }
  });
  const xs = Float64Array.from(events).sort();
  const winding = new Int32Array(polygons.length);
  const active: { readonly edge: (typeof edges)[number]; y: number }[] = [];
  let entered = 0;
  let total = 0;
  for (let k = 0; k + 1 < xs.length; k++) {
    const [x0, x1] = [xs[k]!, xs[k + 1]!];
    const middle = (x0 + x1) / 2;
    if (!(middle > x0 && middle < x1)) continue;
    while (entered < edges.length && edges[entered]!.a.x < middle) active.push({ edge: edges[entered++]!, y: 0 });
    let count = 0;
    for (const item of active) {
      const { a, b } = item.edge;
      if (b.x < middle) continue;
      item.y = a.y + ((b.y - a.y) * (middle - a.x)) / (b.x - a.x);
      let at = count++;
      for (; at > 0 && active[at - 1]!.y > item.y; at--) active[at] = active[at - 1]!;
      active[at] = item;
    }
    active.length = count;
    let covering = 0;
    let bottom = 0;
    let length = 0;
    for (const { edge, y } of active) {
      const before = winding[edge.owner]!;
      const after = (winding[edge.owner] = before + edge.turns);
      if (before === 0 && covering++ === 0) bottom = y;
      else if (after === 0 && --covering === 0) length += y - bottom;
    }
    total += length * (x1 - x0);
  }
  return total;
}

/** 🧹️ The ring without the vertices that lie within {@link SAME_M} of the last kept one: a curve flattened into steps of nanometres (the stroke of a path of a hair-thin leaf) has no vertex the union could tell apart from its neighbour. */
const distinct = (ring: readonly Point[]): Point[] => {
  const kept: Point[] = [];
  for (const p of ring) {
    const last = kept[kept.length - 1];
    if (last === undefined || !within(p.x - last.x, p.y - last.y, SAME_M)) kept.push(p);
  }
  return kept;
};

/** 🥚️ The union of one simple counter-clockwise polygon, as {@link unionPolygons} gives it: the ring itself without repeated and collinear points, nothing when it has no area. No arrangement is built for it. */
export function simpleRing(ring: readonly Point[]): Point[][] {
  const clean = distinct(ring);
  if (clean.length > 1 && within(clean[0]!.x - clean[clean.length - 1]!.x, clean[0]!.y - clean[clean.length - 1]!.y, SAME_M)) clean.pop();
  return clean.length >= 3 && solid(clean) ? dropCollinear([clean]) : [];
}

/** 🌟️ The union of simple polygons (each at least three points, any orientation) as the rings of its boundary; polygons without area, or slivers thinner than a micrometre, are ignored (an empty result then means no polygon had area). A part of such an outline without width that reaches beyond the area stays in the boundary as a line run there and back. Consecutive duplicate points are removed first and collinear points last. The polygons are made an arrangement ({@link arrange}), largest first, whose boundary is the union ({@link boundaryOf}). Should either not come to an end, or should the area of the returned rings differ from the independently computed one ({@link coveredArea}) by more than the resolution times the length of all outlines, a {@link PolygonUnionError} is thrown: polygons with area never silently produce nothing or lose a part. */
export function unionPolygons(input: readonly (readonly Point[])[]): Point[][] {
  const clean = input.map(distinct).map((ring) => (ring.length > 1 && within(ring[0]!.x - ring[ring.length - 1]!.x, ring[0]!.y - ring[ring.length - 1]!.y, SAME_M) ? ring.slice(0, -1) : ring));
  const polygons = clean
    .filter((ring) => ring.length >= 3 && solid(ring))
    .map((ring) => ({ ring: area(ring) < 0 ? [...ring].reverse() : ring, size: Math.abs(area(ring)) }))
    .sort((p, q) => q.size - p.size)
    .map(({ ring }) => ring);
  if (polygons.length === 0) return [];
  const arrangement = arrange(polygons);
  const boundary = arrangement && boundaryOf(arrangement, polygons.length);
  if (boundary === undefined || boundary.length === 0) throw new PolygonUnionError(polygons.length, "the arrangement of its edges closed no boundary", polygons);
  const slack = SAME_M * polygons.reduce((sum, ring) => sum + perimeter(ring, portable.hypot), 0);
  const rings = dropCollinear(boundary);
  const [built, expected] = [rings.reduce((sum, ring) => sum + area(ring), 0), coveredArea(polygons)];
  if (!(Math.abs(built - expected) <= slack)) throw new PolygonUnionError(polygons.length, `the boundary encloses ${built} square metres, the polygons cover ${expected}`, polygons);
  return rings;
}
