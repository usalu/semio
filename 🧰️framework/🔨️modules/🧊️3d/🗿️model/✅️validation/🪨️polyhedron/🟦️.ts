/** 🪨️ Checks closed outward triangular shells, including intersections between the faces of each. */
import { meshIntegrity } from "../../🩻️integrity/🟦️.ts";
import { cross, dot, sub, type V3 } from "../../🧮️math/🟦️.ts";
import * as portable from "../../🧮️math/🎯️portable/🟦️.ts";
import type { Pace } from "../../⏱️operation/🟦️.ts";

type Face = readonly [number, number, number];
const epsilon = 1e-10;
const axes = [0, 1, 2] as const;

function edges(points: V3[]): V3[] {
  return points.map((p, i) => sub(points[(i + 1) % 3]!, p));
}

function separated(pa: V3[], pb: V3[], axis: V3): boolean {
  const length = portable.hypot(...axis);
  if (length < 1e-16) return false;
  const a = pa.map((p) => dot(p, axis)), b = pb.map((p) => dot(p, axis));
  return Math.max(...a) < Math.min(...b) - epsilon * length || Math.max(...b) < Math.min(...a) - epsilon * length;
}

function side(a: V3, b: V3, p: V3, normal: V3): number {
  return dot(cross(sub(b, a), sub(p, a)), normal);
}

function crosses(a: Face, b: Face, points: readonly V3[]): boolean {
  const shared = a.filter((i) => b.includes(i));
  const pa = a.map((i) => points[i]!), pb = b.map((i) => points[i]!);
  const ea = edges(pa), eb = edges(pb);
  const na = cross(ea[0]!, ea[1]!), nb = cross(eb[0]!, eb[1]!);
  const lengthA = portable.hypot(...na), lengthB = portable.hypot(...nb);
  const coplanar = portable.hypot(...cross(na, nb)) <= epsilon * lengthA * lengthB && Math.abs(dot(na, sub(pb[0]!, pa[0]!))) <= epsilon * lengthA;
  if (shared.length === 2) return coplanar && dot(na, nb) < 0;
  if (shared.length === 0) {
    const directions = [na, nb, ...ea.flatMap((x) => eb.map((y) => cross(x, y)))];
    if (coplanar) directions.push(...ea.map((x) => cross(x, na)), ...eb.map((x) => cross(x, nb)));
    return !directions.some((axis) => separated(pa, pb, axis));
  }

  const origin = points[shared[0]!]!;
  function oppositeEdgeHits(ids: Face, face: V3[], normal: V3): boolean {
    const ends = ids.filter((i) => i !== shared[0]).map((i) => points[i]!);
    const p = ends[0]!, q = ends[1]!;
    const h = dot(sub(p, origin), normal), k = dot(sub(q, origin), normal);
    const inside = (v: V3) => face.every((x, i) => side(x, face[(i + 1) % 3]!, v, normal) >= -epsilon * dot(normal, normal));
    if (coplanar) {
      if (inside(p) || inside(q)) return true;
      return face.some((x, i) => {
        const y = face[(i + 1) % 3]!;
        return side(p, q, x, normal) * side(p, q, y, normal) < 0 && side(x, y, p, normal) * side(x, y, q, normal) < 0;
      });
    }
    if (h * k > 0 || Math.abs(h - k) < 1e-20) return false;
    const t = h / (h - k);
    return inside([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]);
  }
  return oppositeEdgeHits(a, pb, nb) || oppositeEdgeHits(b, pa, na);
}

const verdicts = new WeakMap<object, WeakMap<object, "vertices" | "triangles" | "crossing" | null>>();

/** 🧭 Returns the invalid field, `crossing` for closed outward shells one of which passes through itself (a mesh that still renders, but bounds no volume), or null for consistently oriented shells free of that. The verdict is remembered per pair of arrays (instances of one sphere share them, and every scene of a document is validated again), so one shape is checked once. */
export function polyhedronFault(vertices: unknown, triangles: unknown, pace?: Pace): "vertices" | "triangles" | "crossing" | null {
  if (typeof vertices !== "object" || vertices === null || typeof triangles !== "object" || triangles === null) return checked(vertices, triangles, pace);
  const known = verdicts.get(vertices)?.get(triangles);
  if (known !== undefined) return known;
  const verdict = checked(vertices, triangles, pace);
  const perTriangles = verdicts.get(vertices) ?? new WeakMap<object, "vertices" | "triangles" | "crossing" | null>();
  verdicts.set(vertices, perTriangles);
  perTriangles.set(triangles, verdict);
  return verdict;
}

/** 🐚️ The shell of every face (the faces joined through shared vertices) of a surface whose shells are all wound outward, their signed volumes positive; `null` otherwise. */
function outwardShells(points: readonly V3[], faces: readonly Face[]): number[] | null {
  const parent = points.map((_, i) => i);
  const root = (i: number): number => {
    while (parent[i] !== i) i = parent[i] = parent[parent[i]!]!;
    return i;
  };
  for (const [a, b, c] of faces) {
    parent[root(b)] = root(a);
    parent[root(c)] = root(a);
  }
  const volumes = new Map<number, number>();
  for (const [a, b, c] of faces) {
    const [p, q, r] = [points[a]!, points[b]!, points[c]!];
    const shell = root(a);
    volumes.set(shell, (volumes.get(shell) ?? 0) + p[0] * (q[1] * r[2] - q[2] * r[1]) + p[1] * (q[2] * r[0] - q[0] * r[2]) + p[2] * (q[0] * r[1] - q[1] * r[0]));
  }
  return [...volumes.values()].every((volume) => volume > 0) ? faces.map(([a]) => root(a)) : null;
}

function checked(vertices: unknown, triangles: unknown, pace?: Pace): "vertices" | "triangles" | "crossing" | null {
  if (!Array.isArray(vertices) || vertices.length < 4 || !vertices.every((p) => Array.isArray(p) && p.length === 3 && p.every(Number.isFinite))) return "vertices";
  if (!Array.isArray(triangles) || triangles.length < 4 || !triangles.every((t) => Array.isArray(t) && t.length === 3 && t.every((i) => Number.isInteger(i) && i >= 0 && i < vertices.length))) return "triangles";
  const verts = vertices as V3[], faces = triangles as Face[];
  if (new Set(faces.flat()).size !== verts.length) return "vertices";
  const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
  for (const p of verts) for (const i of axes) {
    low[i] = Math.min(low[i]!, p[i]);
    high[i] = Math.max(high[i]!, p[i]);
  }
  const span = Math.max(...axes.map((i) => high[i]! - low[i]!));
  if (!(span > 0)) return "vertices";
  const points = verts.map((p) => axes.map((i) => (p[i] - low[i]!) / span) as V3);
  const shells = outwardShells(points, faces);
  const integrity = meshIntegrity(points.flat(), faces.flat(), { toleranceM: 1e-11 });
  if (integrity.vertices !== verts.length || integrity.degenerate || !integrity.closed || !integrity.manifold || !integrity.oriented || shells === null) return "triangles";
  const bounds = faces.map((ids, face) => {
    const p = ids.map((i) => points[i]!);
    return { ids, shell: shells[face]!, min: axes.map((i) => Math.min(...p.map((v) => v[i]))), max: axes.map((i) => Math.max(...p.map((v) => v[i]))) };
  }).sort((a, b) => a.min[0]! - b.min[0]!);
  for (let i = 0; i < bounds.length; i++) {
    const a = bounds[i]!;
    for (let j = i + 1; j < bounds.length; j++) {
      pace?.tick();
      const b = bounds[j]!;
      if (b.min[0]! > a.max[0]! + epsilon) break;
      if (b.shell !== a.shell || b.min[1]! > a.max[1]! + epsilon || a.min[1]! > b.max[1]! + epsilon || b.min[2]! > a.max[2]! + epsilon || a.min[2]! > b.max[2]! + epsilon) continue;
      if (crosses(a.ids, b.ids, points)) return "crossing";
    }
  }
  return null;
}
