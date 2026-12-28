/** 🔦️ Rays and point tests against the posed solids of one volume body: the stretches of a segment inside solids and the covered heights of a vertical line, over a grid of the triangles in the ground plane; a point on a shared edge of two triangles counts once and containment of a start point is the kernel's `insideAny`.
 *
 * @see ../🟦️.ts — the model rules that ask it
 * @see ../../../🧊️volumes/🧮️measures/🟦️.ts — `insideAny`
 */
import { insideAny } from "../../../🧊️volumes/🧮️measures/🟦️.ts";
import type { World } from "../../../🧊️volumes/🌓️silhouette/🟦️.ts";

/** 🧱️ One posed solid of a body with the role its volume gives it. */
export type Body = World & { readonly role: string; readonly kind?: string };

/** 📍️ A point `(x, height, y of the plan)`. */
export type Vec = readonly [number, number, number];

/** 📏️ The stretch `[from, to]` in metres of a segment (or in heights of a vertical line) that lies inside the solid `solid`. */
export type Span = { readonly from: number; readonly to: number; readonly solid: Body };

const CELL_M = 0.5;
const SAME_HIT_M = 1e-7;
const FLOOR_M = -50;
const TOP_M = 60;

type Triangle = { readonly solid: number; readonly q: Float64Array; readonly a: number; readonly b: number; readonly c: number; readonly box: readonly [number, number, number, number, number, number]; seen: number };

export type Scene = {
  readonly solids: readonly Body[];
  /** 🔪️ The spans of the segment from `p` to `q` inside the solids `keep` admits, sorted by start. */
  readonly spans: (p: Vec, q: Vec, keep?: (solid: Body) => boolean) => Span[];
  /** 🗼️ The covered height intervals of the vertical line at `(x, y)`, sorted by their bottom. */
  readonly column: (x: number, y: number) => Span[];
};

function hit(p: Vec, d: Vec, t: Triangle): number | undefined {
  const { q, a, b, c } = t;
  const e1x = q[b]! - q[a]!, e1y = q[b + 1]! - q[a + 1]!, e1z = q[b + 2]! - q[a + 2]!;
  const e2x = q[c]! - q[a]!, e2y = q[c + 1]! - q[a + 1]!, e2z = q[c + 2]! - q[a + 2]!;
  const hx = d[1] * e2z - d[2] * e2y, hy = d[2] * e2x - d[0] * e2z, hz = d[0] * e2y - d[1] * e2x;
  const det = e1x * hx + e1y * hy + e1z * hz;
  if (Math.abs(det) < 1e-12) return undefined;
  const sx = p[0] - q[a]!, sy = p[1] - q[a + 1]!, sz = p[2] - q[a + 2]!;
  const u = (sx * hx + sy * hy + sz * hz) / det;
  if (u < -1e-9 || u > 1 + 1e-9) return undefined;
  const rx = sy * e1z - sz * e1y, ry = sz * e1x - sx * e1z, rz = sx * e1y - sy * e1x;
  const v = (d[0] * rx + d[1] * ry + d[2] * rz) / det;
  if (v < -1e-9 || u + v > 1 + 1e-9) return undefined;
  return (e2x * rx + e2y * ry + e2z * rz) / det;
}

/** 🏗️ The scene of the posed solids of one body. */
export function sceneOf(solids: readonly Body[]): Scene {
  const cells = new Map<number, Triangle[]>();
  const key = (i: number, j: number): number => (i + 4096) * 8192 + (j + 4096);
  const cellOf = (v: number): number => Math.floor(v / CELL_M);
  const boxes = solids.map((solid) => {
    const box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity] as [number, number, number, number, number, number];
    solid.positions.forEach((value, index) => {
      box[index % 3] = Math.min(box[index % 3]!, value);
      box[3 + (index % 3)] = Math.max(box[3 + (index % 3)]!, value);
    });
    return box;
  });
  solids.forEach((solid, index) => {
    const q = solid.positions;
    for (let t = 0; t < solid.indices.length; t += 3) {
      const a = solid.indices[t]! * 3, b = solid.indices[t + 1]! * 3, c = solid.indices[t + 2]! * 3;
      const low = (k: number): number => Math.min(q[a + k]!, q[b + k]!, q[c + k]!) - 1e-6;
      const high = (k: number): number => Math.max(q[a + k]!, q[b + k]!, q[c + k]!) + 1e-6;
      const triangle: Triangle = { solid: index, q, a, b, c, box: [low(0), low(1), low(2), high(0), high(1), high(2)], seen: 0 };
      for (let i = cellOf(triangle.box[0]); i <= cellOf(triangle.box[3]); i++)
        for (let j = cellOf(triangle.box[2]); j <= cellOf(triangle.box[5]); j++) {
          const at = key(i, j);
          const list = cells.get(at);
          if (list === undefined) cells.set(at, [triangle]);
          else list.push(triangle);
        }
    }
  });
  let stamp = 0;
  const near = new Set<number>();
  const spans = (p: Vec, q: Vec, keep: (solid: Body) => boolean = () => true): Span[] => {
    const length = Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]);
    const d: Vec = [(q[0] - p[0]) / length, (q[1] - p[1]) / length, (q[2] - p[2]) / length];
    const x0 = Math.min(p[0], q[0]), y0 = Math.min(p[1], q[1]), z0 = Math.min(p[2], q[2]);
    const x1 = Math.max(p[0], q[0]), y1 = Math.max(p[1], q[1]), z1 = Math.max(p[2], q[2]);
    const hits = new Map<number, number[]>();
    near.clear();
    stamp++;
    for (let i = cellOf(x0); i <= cellOf(x1); i++)
      for (let j = cellOf(z0); j <= cellOf(z1); j++)
        for (const triangle of cells.get(key(i, j)) ?? []) {
          if (triangle.seen === stamp) continue;
          triangle.seen = stamp;
          near.add(triangle.solid);
          const box = triangle.box;
          if (box[0] > x1 || box[3] < x0 || box[1] > y1 || box[4] < y0 || box[2] > z1 || box[5] < z0) continue;
          const t = hit(p, d, triangle);
          if (t === undefined || t < 0) continue;
          const list = hits.get(triangle.solid);
          if (list === undefined) hits.set(triangle.solid, [t]);
          else list.push(t);
        }
    const out: Span[] = [];
    for (const index of near) {
      const box = boxes[index]!;
      const found = hits.get(index);
      const holds = (v: Vec): boolean => v[0] >= box[0] && v[0] <= box[3] && v[1] >= box[1] && v[1] <= box[4] && v[2] >= box[2] && v[2] <= box[5] && insideAny([solids[index]!], v);
      if (found === undefined && !holds(p)) continue;
      const solid = solids[index]!;
      if (!keep(solid)) continue;
      const list = (found ?? []).sort((a, b) => a - b).filter((t, at, all) => at === 0 || t - all[at - 1]! > SAME_HIT_M);
      let from: number | undefined = holds(p) ? 0 : undefined;
      for (const t of list) {
        if (from === undefined) from = t;
        else {
          if (from < length) out.push({ from, to: Math.min(t, length), solid });
          from = undefined;
        }
      }
      if (from !== undefined && from < length && (found === undefined || holds(q))) out.push({ from, to: length, solid });
    }
    return out.sort((a, b) => a.from - b.from);
  };
  const columns = new Map<string, Span[]>();
  const column = (x: number, y: number): Span[] => {
    const at = `${x.toFixed(5)},${y.toFixed(5)}`;
    let found = columns.get(at);
    if (found === undefined) {
      found = spans([x, FLOOR_M, y], [x, TOP_M, y]).map(({ from, to, solid }) => ({ from: from + FLOOR_M, to: to + FLOOR_M, solid }));
      columns.set(at, found);
    }
    return found;
  };
  return { solids, spans, column };
}

/** 🪢️ Spans joined into runs: stretches that overlap or lie within `gap` of each other. */
export function runsOf(spans: readonly Span[], gap = 1e-4): { readonly from: number; readonly to: number; readonly solids: readonly Body[] }[] {
  const out: { from: number; to: number; solids: Body[] }[] = [];
  for (const { from, to, solid } of [...spans].sort((a, b) => a.from - b.from)) {
    const last = out[out.length - 1];
    if (last !== undefined && from <= last.to + gap) {
      last.to = Math.max(last.to, to);
      last.solids.push(solid);
    } else out.push({ from, to, solids: [solid] });
  }
  return out;
}
