/** 🧩 Adaptive alpha-mask coverage over texture cell boundaries. */
import type { Slices } from "../⏱️slices/🟦️.ts";
import { clipAlphaRange, clipFilteredAlpha, type AlphaWrap, type Barycentric, type Uv } from "./alpha-coverage.ts";

/** 🗺️ Alpha sampling and conservative bounds in mapped texture coordinates. */
export type AlphaField = {
  uv: readonly [Uv, Uv, Uv];
  width: number;
  height: number;
  linear: boolean;
  wrapS: AlphaWrap;
  wrapT: AlphaWrap;
  sample(u: number, v: number): number;
  bounds(u0: number, v0: number, u1: number, v1: number): readonly [number, number];
};

const nodeLimit = 32768;
const outputLimit = 8192;

function coordinate(point: Barycentric, field: AlphaField, axis: 0 | 1): number {
  return point[0] * field.uv[0][axis] + point[1] * field.uv[1][axis] + point[2] * field.uv[2][axis];
}

/** 🎭️ Prunes uniform regions before resolving ambiguous texture cells; undefined requests fallback. */
export async function adaptiveAlphaMask(vertices: readonly Barycentric[], fields: readonly AlphaField[], baseAlpha: (point: Barycentric) => number, cutoff: number, slices: Slices): Promise<Barycentric[][] | undefined> {
  slices.signal?.throwIfAborted();
  const pending: Barycentric[][] = vertices.length >= 3 ? [[...vertices]] : [];
  const result: Barycentric[][] = [];
  let work = 0;
  while (pending.length) {
    if (++work > nodeLimit || result.length >= outputLimit) return undefined;
    if (slices.due()) await slices.pause();
    const polygon = pending.pop()!;
    const base = polygon.map(baseAlpha);
    if (base.some(value => !Number.isFinite(value) || value < 0)) return undefined;
    let min = Math.min(...base), max = Math.max(...base);
    let split: { field: AlphaField; axis: 0 | 1; boundary: number; score: number } | undefined;
    for (const field of fields) {
      const ranges = ([0, 1] as const).map(axis => {
        const values = polygon.map(point => coordinate(point, field, axis));
        return [Math.min(...values), Math.max(...values)] as const;
      });
      const [lo, hi] = field.bounds(ranges[0]![0], ranges[1]![0], ranges[0]![1], ranges[1]![1]);
      if (!Number.isFinite(lo) || !Number.isFinite(hi) || lo < 0 || hi < lo) return undefined;
      min *= lo;
      max *= hi;
      for (const axis of [0, 1] as const) {
        const [left, right] = ranges[axis]!, size = axis === 0 ? field.width : field.height;
        const wrap = axis === 0 ? field.wrapS : field.wrapT;
        const offset = field.linear ? 0.5 : 0;
        let first = Math.floor(left * size - offset) + 1, last = Math.ceil(right * size - offset) - 1;
        if (wrap === "clamp") {
          first = Math.max(first, field.linear ? 0 : 1);
          last = Math.min(last, size - 1);
        }
        if (first > last) continue;
        if (!Number.isSafeInteger(first) || !Number.isSafeInteger(last)) return undefined;
        const index = Math.max(first, Math.min(last, Math.round((left + right) * size / 2 - offset)));
        const boundary = (index + offset) / size;
        if (!(left < boundary && boundary < right)) continue;
        const score = (right - left) * size;
        if (!split || score > split.score) split = { field, axis, boundary, score };
      }
    }
    if (max < cutoff) continue;
    if (min >= cutoff) { result.push(polygon); continue; }
    if (split) {
      const { field, axis, boundary } = split;
      const at = (point: Barycentric) => coordinate(point, field, axis);
      const lower = clipAlphaRange(polygon, at, -Infinity, boundary);
      const upper = clipAlphaRange(polygon, at, boundary);
      if (lower.length) pending.push(lower);
      if (upper.length) pending.push(upper);
      continue;
    }
    const center = [0, 1, 2].map(axis => polygon.reduce((sum, point) => sum + point[axis]!, 0) / polygon.length) as unknown as Barycentric;
    const nearest = fields.map(field => field.linear ? 1 : field.sample(coordinate(center, field, 0), coordinate(center, field, 1)));
    const alpha = (point: Barycentric) => fields.reduce((value, field, index) => value * (field.linear ? field.sample(coordinate(point, field, 0), coordinate(point, field, 1)) : nearest[index]!), baseAlpha(point));
    for (const fragment of clipFilteredAlpha(polygon, alpha, cutoff, 4)) {
      if (++work > nodeLimit || result.length >= outputLimit) return undefined;
      if (slices.due()) await slices.pause();
      if (fragment) result.push(fragment);
    }
  }
  return result;
}
