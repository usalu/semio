/** 🧰 Shared tools of the volume cure: the catalog file of a plant read and written in its own serialisation (its indent, and the arrays it keeps on one line), convex hulls, world and bone-local coordinates of the solids of a scale.
 * @see ./typify.ts */
import { readFileSync, writeFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

export type V3 = [number, number, number];
export type Json = any;
export const CATALOG = `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation`;
export const catalogFile = (slug: string): string => `${CATALOG}/${slug}/🔣️.json`;

/** 🖋️ How a catalog file is written: its indent (none: one line) and which arrays stand on one line (`mesh`: the `vertices` and `triangles` of a solid; `numeric`: every array of numbers or of arrays of numbers; `none`: no array). */
export type Style = { readonly indent: number | undefined; readonly inline: "none" | "mesh" | "numeric" };

/** 📖 A document with the serialisation it was read in. */
export function read(file: string): { doc: Json; indent: Style; text: string } {
  const text = readFileSync(file, "utf8");
  const doc = JSON.parse(text);
  const indent = text.startsWith("{\n") ? text.indexOf('"') - 2 : undefined;
  const inline = /"(translation|at)": \[-?\d/.test(text) ? "numeric" : /"vertices": \[\[/.test(text) ? "mesh" : "none";
  return { doc, indent: { indent, inline }, text };
}
const numeric = (v: Json): boolean => Array.isArray(v) && v.every((x) => typeof x === "number" || (Array.isArray(x) && x.length > 0 && x.every((y: Json) => typeof y === "number")));
/** 🖨️ The text of a document in a {@link Style}. */
export function serialise(doc: Json, style: Style): string {
  if (style.indent === undefined) return `${JSON.stringify(doc)}\n`;
  if (style.inline === "none") return `${JSON.stringify(doc, null, style.indent)}\n`;
  const step = " ".repeat(style.indent);
  const out = (v: Json, pad: string, key: string | undefined): string => {
    if (v === null || typeof v !== "object") return JSON.stringify(v);
    if (Array.isArray(v)) {
      if (v.length === 0) return "[]";
      if (style.inline === "numeric" ? numeric(v) : (key === "vertices" || key === "triangles") && numeric(v)) return JSON.stringify(v);
      return `[\n${v.map((x) => `${pad}${step}${out(x, pad + step, undefined)}`).join(",\n")}\n${pad}]`;
    }
    const keys = Object.keys(v).filter((k) => v[k] !== undefined);
    if (keys.length === 0) return "{}";
    return `{\n${keys.map((k) => `${pad}${step}${JSON.stringify(k)}: ${out(v[k], pad + step, k)}`).join(",\n")}\n${pad}}`;
  };
  return `${out(doc, "", undefined)}\n`;
}
export function write(file: string, doc: Json, style: Style): void {
  writeFileSync(file, serialise(doc, style));
}

export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const r5 = (x: number): number => Math.round(x * 1e5) / 1e5 + 0;

/** 🥚 The convex hull of points as outward triangles over the indices of `points` (incremental, a point within `eps` of the hull is left out). */
export function hull(points: readonly V3[], eps = 1e-9): [number, number, number][] {
  const n = points.length;
  if (n < 4) throw new Error("hull needs four points");
  let i0 = 0, i1 = 0;
  for (let i = 0; i < n; i++) { if (points[i]![0] < points[i0]![0]) i0 = i; if (points[i]![0] > points[i1]![0]) i1 = i; }
  if (i0 === i1) { for (let i = 0; i < n; i++) { if (points[i]![1] < points[i0]![1]) i0 = i; if (points[i]![1] > points[i1]![1]) i1 = i; } }
  const d01 = sub(points[i1]!, points[i0]!);
  let i2 = -1, best = 0;
  for (let i = 0; i < n; i++) { const c = cross(d01, sub(points[i]!, points[i0]!)); const a = dot(c, c); if (a > best) { best = a; i2 = i; } }
  if (i2 < 0) throw new Error("collinear points");
  const nrm = cross(d01, sub(points[i2]!, points[i0]!));
  let i3 = -1; best = 0;
  for (let i = 0; i < n; i++) { const v = Math.abs(dot(nrm, sub(points[i]!, points[i0]!))); if (v > best) { best = v; i3 = i; } }
  if (i3 < 0) throw new Error("coplanar points");
  const scale = Math.sqrt(dot(nrm, nrm));
  type Face = { v: [number, number, number]; n: V3; d: number; alive: boolean };
  const faces: Face[] = [];
  const centre: V3 = [0, 1, 2].map((k) => (points[i0]![k]! + points[i1]![k]! + points[i2]![k]! + points[i3]![k]!) / 4) as V3;
  const make = (a: number, b: number, c: number): Face => {
    let nn = cross(sub(points[b]!, points[a]!), sub(points[c]!, points[a]!));
    const len = Math.sqrt(dot(nn, nn)) || 1;
    nn = [nn[0] / len, nn[1] / len, nn[2] / len];
    let v: [number, number, number] = [a, b, c];
    if (dot(nn, sub(centre, points[a]!)) > 0) { nn = [-nn[0], -nn[1], -nn[2]]; v = [a, c, b]; }
    return { v, n: nn, d: dot(nn, points[a]!), alive: true };
  };
  faces.push(make(i0, i1, i2), make(i0, i1, i3), make(i0, i2, i3), make(i1, i2, i3));
  const tol = eps * Math.max(1, Math.sqrt(scale));
  const used = new Set([i0, i1, i2, i3]);
  for (let p = 0; p < n; p++) {
    if (used.has(p)) continue;
    if (!faces.some((f) => f.alive && dot(f.n, points[p]!) - f.d > tol)) continue;
    const visible = faces.filter((f) => f.alive && dot(f.n, points[p]!) - f.d > -tol);
    const edges = new Map<string, [number, number]>();
    for (const f of visible) {
      f.alive = false;
      for (let k = 0; k < 3; k++) {
        const [a, b] = [f.v[k]!, f.v[(k + 1) % 3]!];
        if (edges.has(`${b},${a}`)) edges.delete(`${b},${a}`);
        else edges.set(`${a},${b}`, [a, b]);
      }
    }
    for (const [a, b] of edges.values()) faces.push(make(a, b, p));
  }
  return faces.filter((f) => f.alive).map((f) => f.v);
}

/** 🌍 The body solids of a scale in the world at the default pose, with the frames of the bones. */
export function worldOf(asset: Json, d: number, list: "body" | "thermal" | "structure" = "body"): { worlds: readonly World[]; frames: Record<string, { o: V3; u: V3; v: V3; w: V3 }> } {
  const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
  const body = worldSolids(asset as never, state.bones as never, d, "body") as readonly World[];
  const worlds = list === "body" ? body : (worldSolids(asset as never, state.bones as never, d, list, body) as readonly World[]);
  const vec = (p: { x: number; y: number; z: number }): V3 => [p.x, p.y, p.z];
  const frames = Object.fromEntries(Object.entries(state.bones as Record<string, { frame: { o: any; u: any; v: any; w: any } }>).map(([id, b]) => [id, { o: vec(b.frame.o), u: vec(b.frame.u), v: vec(b.frame.v), w: vec(b.frame.w) }]));
  return { worlds, frames };
}
export const pointsOf = (w: World): V3[] => Array.from({ length: w.positions.length / 3 }, (_, i) => [w.positions[i * 3]!, w.positions[i * 3 + 1]!, w.positions[i * 3 + 2]!] as V3);
export const toLocal = (f: { o: V3; u: V3; v: V3; w: V3 }, p: V3): V3 => { const q = sub(p, f.o); return [dot(q, f.u), dot(q, f.v), dot(q, f.w)]; };
export const softIdsOf = (asset: Json, d: number): Set<string> => {
  const soft = new Set((asset.thermal.regions as Json[]).filter((r) => r.areaBasis === "exchange" || ["foliage", "fur", "feather", "hair"].includes(r.kind)).map((r) => r.id));
  return new Set((asset.volumes[String(d)].thermal as Json[]).flatMap((s) => (s.of !== undefined && soft.has(s.region) ? [s.of as string] : [])));
};
export type Frame = { o: V3; u: V3; v: V3; w: V3 };
export const toWorld = (f: Frame, p: V3): V3 => [f.o[0] + p[0] * f.u[0] + p[1] * f.v[0] + p[2] * f.w[0], f.o[1] + p[0] * f.u[1] + p[1] * f.v[1] + p[2] * f.w[1], f.o[2] + p[0] * f.u[2] + p[1] * f.v[2] + p[2] * f.w[2]];
export const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const mul = (a: V3, s: number): V3 => [a[0] * s, a[1] * s, a[2] * s];
export const len = (a: V3): number => Math.hypot(a[0], a[1], a[2]);
/** 📍 The point of triangle abc nearest to p. */
export function nearestOnTriangle(p: V3, a: V3, b: V3, c: V3): V3 {
  const [ab, ac, ap] = [sub(b, a), sub(c, a), sub(p, a)];
  const [d1, d2] = [dot(ab, ap), dot(ac, ap)];
  if (d1 <= 0 && d2 <= 0) return a;
  const bp = sub(p, b);
  const [d3, d4] = [dot(ab, bp), dot(ac, bp)];
  if (d3 >= 0 && d4 <= d3) return b;
  const vc = d1 * d4 - d3 * d2;
  if (vc <= 0 && d1 >= 0 && d3 <= 0) return add(a, mul(ab, d1 / (d1 - d3)));
  const cp = sub(p, c);
  const [d5, d6] = [dot(ab, cp), dot(ac, cp)];
  if (d6 >= 0 && d5 <= d6) return c;
  const vb = d5 * d2 - d1 * d6;
  if (vb <= 0 && d2 >= 0 && d6 <= 0) return add(a, mul(ac, d2 / (d2 - d6)));
  const va = d3 * d6 - d5 * d4;
  if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) return add(b, mul(sub(c, b), (d4 - d3) / (d4 - d3 + (d5 - d6))));
  const k = 1 / (va + vb + vc);
  return add(a, add(mul(ab, vb * k), mul(ac, vc * k)));
}
/** 📏 The smallest distance from the vertices of one mesh to the faces of another and back: the gap, the point on `from` and the point on `to` (vertex against face, so an edge against an edge may be a little closer still). */
export function meshGap(from: World, to: World): { gap: number; a: V3; b: V3 } {
  const [pa, pb] = [pointsOf(from), pointsOf(to)];
  let best = { gap: Infinity, a: pa[0]!, b: pb[0]! };
  const pass = (ps: V3[], qs: V3[], idx: ArrayLike<number>, swap: boolean): void => {
    for (const p of ps) for (let k = 0; k < idx.length; k += 3) {
      const q = nearestOnTriangle(p, qs[idx[k]!]!, qs[idx[k + 1]!]!, qs[idx[k + 2]!]!);
      const g = len(sub(p, q));
      if (g < best.gap) best = swap ? { gap: g, a: q, b: p } : { gap: g, a: p, b: q };
    }
  };
  pass(pa, pb, to.indices, false);
  pass(pb, pa, from.indices, true);
  return best;
}
