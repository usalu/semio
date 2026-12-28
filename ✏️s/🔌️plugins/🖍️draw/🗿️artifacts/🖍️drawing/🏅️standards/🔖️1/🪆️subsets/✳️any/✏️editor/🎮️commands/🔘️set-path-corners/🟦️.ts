/** 🔘️ The planner of `set-path-corners`; twin of the Rust command. */
import { cornerVertices, type Corner } from "../../../🧬️schema/🧮️geometry/🔘️corner-rounding/🟦️.ts";
import type { PathGeometrySegment as Segment } from "../../../🧬️schema/🟦️.ts";

/** 🧮️ The new list, or `null` when nothing changes; radius zero removes, no `index` means every corner. */
export function planPathCorners(segments: readonly Segment[], current: readonly Corner[], index: number | null, radius: number): Corner[] | null {
  if (!(Number.isFinite(radius) && radius >= 0)) throw new Error("drawing.input.radius");
  const roundable = cornerVertices(segments), next = new Map(current.map(corner => [corner.index, corner.radius]));
  if (index !== null && !roundable.includes(index) && !next.has(index)) throw new Error("drawing.path.corner-missing");
  for (const target of index === null ? roundable : [index]) if (radius === 0) next.delete(target); else next.set(target, radius);
  const list = [...next].sort((a, b) => a[0] - b[0]).map(([index, radius]) => ({ index, radius }));
  return list.length === current.length && list.every((corner, k) => corner.index === current[k]!.index && corner.radius === current[k]!.radius) ? null : list;
}
