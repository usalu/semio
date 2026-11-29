/** 🧷️ The ops of the refit of lane REFIT-A and how one applies to an asset in place; see `refit.ts` for what each means. `applyOp` returns what it did and throws when what it names is missing. */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { project, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { unionPolygons } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔺️polygon/🟦️.ts";

type P = { x: number; y: number };
type V = [number, number, number];
type Q = [number, number, number, number];
export const VIEWS = ["elevation", "front", "plan"];
const r6 = (n: number): number => Math.round(n * 1e6) / 1e6;
const rotate = ([x, y, z, w]: Q, [a, b, c]: V): V => {
  const [tx, ty, tz] = [2 * (y * c - z * b), 2 * (z * a - x * c), 2 * (x * b - y * a)];
  return [a + w * tx + (y * tz - z * ty), b + w * ty + (z * tx - x * tz), c + w * tz + (x * ty - y * tx)];
};
const times = ([ax, ay, az, aw]: Q, [bx, by, bz, bw]: Q): Q => [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz];
const towards = (d: V): Q => {
  if (d[2] < -0.999999) return [1, 0, 0, 0];
  const q: Q = [-d[1], d[0], 0, 1 + d[2]];
  const n = Math.hypot(...q);
  return q.map((c) => r6(c / n)) as Q;
};

/** 🧭️ The plane of a loft section that names none, as a quaternion: perpendicular to the path through the centres (central difference, one-sided at the ends), x the bone axis u projected perpendicular to the path (w when the path runs along u), y = path x x; the rule of `loftRings` of the evaluation. */
function planeOf(sections: readonly any[], i: number): Q {
  const last = sections.length - 1;
  const unit = (v: V): V => { const n = Math.hypot(...v); return [v[0] / n, v[1] / n, v[2] / n]; };
  const [from, to] = [sections[Math.max(0, i - 1)].at as V, sections[Math.min(last, i + 1)].at as V];
  const travel: V = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
  const whole: V = [sections[last].at[0] - sections[0].at[0], sections[last].at[1] - sections[0].at[1], sections[last].at[2] - sections[0].at[2]];
  const t = Math.hypot(...travel) > 1e-12 ? unit(travel) : Math.hypot(...whole) > 1e-12 ? unit(whole) : ([0, 0, 1] as V);
  const along: V = [1 - t[0] * t[0], -t[1] * t[0], -t[2] * t[0]];
  const x = unit(Math.hypot(...along) < 1e-6 ? [-t[0] * t[2], -t[1] * t[2], 1 - t[2] * t[2]] : along);
  const y: V = [t[1] * x[2] - t[2] * x[1], t[2] * x[0] - t[0] * x[2], t[0] * x[1] - t[1] * x[0]];
  const [m00, m10, m20, m01, m11, m21, m02, m12, m22] = [x[0], x[1], x[2], y[0], y[1], y[2], t[0], t[1], t[2]];
  const trace = m00 + m11 + m22;
  if (trace > 0) { const k = 2 * Math.sqrt(trace + 1); return [(m21 - m12) / k, (m02 - m20) / k, (m10 - m01) / k, k / 4]; }
  if (m00 > m11 && m00 > m22) { const k = 2 * Math.sqrt(1 + m00 - m11 - m22); return [k / 4, (m01 + m10) / k, (m02 + m20) / k, (m21 - m12) / k]; }
  if (m11 > m22) { const k = 2 * Math.sqrt(1 + m11 - m00 - m22); return [(m01 + m10) / k, k / 4, (m12 + m21) / k, (m02 - m20) / k]; }
  const k = 2 * Math.sqrt(1 + m22 - m00 - m11);
  return [(m02 + m20) / k, (m12 + m21) / k, k / 4, (m10 - m01) / k];
}

/** 🥖️ The loft sections that state a body solid in the frame of its bone (a moved or turned loft with its sections moved and turned; a section of a turned loft that names no plane gets the plane the path gives it). */
export function sectionsOf(solid: any): any[] {
  if (solid.repeat !== undefined) throw new Error(`solid "${solid.id}" repeats: not a single loft`);
  if (solid.kind === "loft") {
    const { translation, rotation, ...other } = solid.transform ?? {};
    if (Object.keys(other).length > 0) throw new Error(`loft "${solid.id}" has a transform no section states`);
    const sections = solid.sections as any[];
    return sections.map((section, i) => {
      const at = rotation === undefined ? (section.at as V) : rotate(rotation, section.at);
      const moved: any = { ...structuredClone(section), at: at.map((c, k) => r6(c + (translation?.[k] ?? 0))) };
      if (rotation !== undefined) moved.rotation = times(rotation, section.rotation ?? planeOf(sections, i)).map(r6);
      return moved;
    });
  }
  if (solid.kind === "ellipsoid") {
    const q: Q = solid.transform?.rotation ?? [0, 0, 0, 1];
    const t: V = solid.transform?.translation ?? [0, 0, 0];
    const [rx, ry, rz] = solid.radii as V;
    return Array.from({ length: 16 }, (_, m) => {
      const angle = (Math.PI * (m + 0.5)) / 16;
      const p = rotate(q, [0, 0, -rz * Math.cos(angle)]);
      return { at: [r6(t[0] + p[0]), r6(t[1] + p[1]), r6(t[2] + p[2])], rx: r6(rx * Math.sin(angle)), ry: r6(ry * Math.sin(angle)), rotation: q };
    });
  }
  if (solid.kind === "capsule") {
    if (solid.transform !== undefined || Object.keys(solid).some((k) => !["id", "kind", "bone", "material", "role", "tone", "p0", "p1", "r0", "r1", "weights", "tags"].includes(k))) throw new Error(`capsule "${solid.id}" is not two plain spheres`);
    const [p0, p1, r0, r1] = [solid.p0 as V, solid.p1 as V, solid.r0 as number, solid.r1 as number];
    const d: V = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    const length = Math.hypot(...d);
    const axis = d.map((c) => c / length) as V;
    const rotation = towards(axis);
    const slope = Math.asin(Math.max(-1, Math.min(1, (r0 - r1) / length)));
    const ring = (centre: V, radius: number, angle: number) => ({ at: centre.map((c, k) => r6(c - radius * Math.cos(angle) * axis[k]!)), rx: r6(radius * Math.sin(angle)), ry: r6(radius * Math.sin(angle)), rotation });
    const tangent = Math.PI / 2 + slope;
    const steps = 5;
    return [...Array.from({ length: steps }, (_, m) => ring(p0, r0, 0.12 + ((tangent - 0.12) * m) / (steps - 1))), ...Array.from({ length: steps }, (_, m) => ring(p1, r1, tangent + ((Math.PI - 0.12 - tangent) * m) / (steps - 1)))];
  }
  throw new Error(`solid "${solid.id}" is a ${solid.kind}: no loft states it`);
}

const PAINT = ["role", "z", "filled", "tone", "region", "regions", "material", "hatch", "penMm"];

const stateOf = (asset: any, scale: string): any => evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
const areaOf = (ring: readonly P[]): number => ring.reduce((sum, p, k) => sum + p.x * ring[(k + 1) % ring.length]!.y - ring[(k + 1) % ring.length]!.x * p.y, 0) / 2;
const simplify = (ring: readonly P[], tolerance: number): P[] => {
  const far = (l: readonly P[]): P[] => {
    if (l.length < 3) return [...l];
    const [a, b] = [l[0]!, l[l.length - 1]!];
    const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
    let [at, most] = [0, 0];
    for (let i = 1; i < l.length - 1; i++) { const d = Math.abs((b.x - a.x) * (l[i]!.y - a.y) - (b.y - a.y) * (l[i]!.x - a.x)) / length; if (d > most) { most = d; at = i; } }
    return most <= tolerance ? [a, b] : [...far(l.slice(0, at + 1)).slice(0, -1), ...far(l.slice(at))];
  };
  let split = 0;
  for (let i = 1; i < ring.length; i++) if (Math.hypot(ring[i]!.x - ring[0]!.x, ring[i]!.y - ring[0]!.y) > Math.hypot(ring[split]!.x - ring[0]!.x, ring[split]!.y - ring[0]!.y)) split = i;
  return [...far(ring.slice(0, split + 1)).slice(0, -1), ...far([...ring.slice(split), ring[0]!]).slice(0, -1)];
};

/** 🧮️ The union of many polygons by halves (each half joined first, its holes left out), which keeps every single union small; a union the polygon module cannot close is tried again with one half moved by less than a micrometre. */
const joined = (polygons: P[][]): P[][] => {
  if (polygons.length <= 16) return unionPolygons(polygons).filter((ring) => areaOf(ring) > 0);
  const half = polygons.length >> 1;
  const [left, right] = [joined(polygons.slice(0, half)), joined(polygons.slice(half))];
  for (const nudge of [0, 3e-7, -5e-7, 9e-7]) {
    try { return unionPolygons([...left, ...right.map((ring) => ring.map((p) => ({ x: p.x + nudge, y: p.y + nudge * 0.7 })))]).filter((ring) => areaOf(ring) > 0); } catch (error) { if (nudge === 9e-7) throw error; }
  }
  return [];
};

/** 🔦️ The outline of named body solids in one view of the default pose: the exact union of their projected triangles, simplified to a twentieth of the smallest feature; one piece, holes left out. */
export function outlineOf(asset: any, scale: string, view: string, ids: readonly string[]): P[] {
  const state = stateOf(asset, scale);
  const solids = (worldSolids(asset, state.bones as never, Number(scale)) as any[]).filter((w) => ids.includes(w.id));
  if (solids.length !== ids.length) throw new Error(`1:${scale} has not every body solid of ${ids.join(", ")}`);
  const triangles: P[][] = [];
  for (const w of solids) for (let i = 0; i < w.indices.length; i += 3) {
    const t = [0, 1, 2].map((k) => { const j = 3 * w.indices[i + k]; return project(view as never, w.positions[j], w.positions[j + 1], w.positions[j + 2]) as P; });
    const area = areaOf(t);
    if (Math.abs(area) > 1e-10) triangles.push(area > 0 ? t : [t[0]!, t[2]!, t[1]!]);
  }
  const feature = featureOf(Number(scale)) as number;
  const rings = joined(triangles.sort((p, q) => p[0]!.x - q[0]!.x)).map((ring) => ({ ring, area: areaOf(ring) })).sort((a, b) => b.area - a.area);
  if (rings.length === 0) throw new Error(`${ids.join(", ")} project to nothing in the ${view}`);
  if (rings.length > 1 && rings[1]!.area > (feature / 2) ** 2) throw new Error(`${ids.join(", ")} project to ${rings.length} pieces in the ${view}`);
  return simplify(rings[0]!.ring, feature / 20);
}

/** 🧲️ The plate that shows a ring in one view of the default pose: a profile on the plane of the bone that faces the view most, swept 0.004 mm at the middle depth of the solids, so the full 3D frame of the bone carries it in every pose (the plates of batch R4-P). Returns the profile points and the `solid` hint; throws when the placed plate misses the ring by more than 0.05 mm. */
function plateFor(asset: any, scale: string, view: string, shape: any, target: readonly P[], ids: readonly string[]): { points: number[][]; solid: any } {
  const state = stateOf(asset, scale);
  const now = state.bones[shape.bone].frame as Record<"o" | "u" | "v" | "w", { x: number; y: number; z: number }>;
  const f = { o: [now.o.x, now.o.y, now.o.z] as V, u: [now.u.x, now.u.y, now.u.z] as V, v: [now.v.x, now.v.y, now.v.z] as V, w: [now.w.x, now.w.y, now.w.z] as V };
  const rest = (restFrames(asset.rig) as any)[shape.bone].frame as { o: V };
  const flat = (x: V): P => project(view as never, x[0], x[1], x[2]) as P;
  const zero = flat([0, 0, 0]);
  const along = (x: V): P => { const p = flat(x); return { x: p.x - zero.x, y: p.y - zero.y }; };
  const seen = (["u", "v", "w"] as const).map((k) => ({ k, size: Math.hypot(along(f[k]).x, along(f[k]).y) })).sort((p, q) => p.size - q.size);
  const sweep = seen[0]!.k;
  const [e1, e2] = sweep === "w" ? [f.u, f.v] : sweep === "v" ? [f.u, f.w] : [f.v, f.w];
  let [low, high] = [Infinity, -Infinity];
  for (const w of (worldSolids(asset, state.bones as never, Number(scale)) as any[]).filter((q) => ids.includes(q.id))) for (let i = 0; i < w.positions.length; i += 3) {
    const depth = (w.positions[i] - f.o[0]) * f[sweep][0] + (w.positions[i + 1] - f.o[1]) * f[sweep][1] + (w.positions[i + 2] - f.o[2]) * f[sweep][2];
    low = Math.min(low, depth); high = Math.max(high, depth);
  }
  const middle = (low + high) / 2;
  const origin = flat([f.o[0] + middle * f[sweep][0], f.o[1] + middle * f[sweep][1], f.o[2] + middle * f[sweep][2]]);
  const [a, b] = [along(e1), along(e2)];
  const det = a.x * b.y - b.x * a.y;
  if (Math.abs(det) < 1e-6) throw new Error(`the bone of "${shape.id}" has no plane towards the ${view}`);
  const points = target.map((p) => [r5((b.y * (p.x - origin.x) - b.x * (p.y - origin.y)) / det), r5((-a.y * (p.x - origin.x) + a.x * (p.y - origin.y)) / det)]);
  const base = sweep === "w" ? rest.o[2] : 0;
  const solid = { kind: "extruded", sweep, z0: r6(middle + base - 2e-6), z1: r6(middle + base + 2e-6) };
  const list = asset.representations[scale].geometry[view] as any[];
  const at = list.indexOf(shape);
  const copy = { ...asset, representations: { ...asset.representations, [scale]: { ...asset.representations[scale], geometry: { ...asset.representations[scale].geometry, [view]: list.map((q, k) => (k === at ? { ...shape, points, solid } : q)) } } } };
  const placed = (stateOf(copy, scale).shapes[view] as any[]).find((e) => e.shape.id === shape.id && e.shape.bone === shape.bone);
  const miss = Math.max(...target.map((p) => Math.min(...(placed.rings as P[][]).flatMap((ring) => ring.map((q, i) => { const n = ring[(i + 1) % ring.length]!; const [dx, dy] = [n.x - q.x, n.y - q.y]; const t = Math.max(0, Math.min(1, ((p.x - q.x) * dx + (p.y - q.y) * dy) / (dx * dx + dy * dy || 1))); return Math.hypot(p.x - q.x - t * dx, p.y - q.y - t * dy); })))));
  if (!(miss < 5e-5)) throw new Error(`the plate of "${shape.id}" (sweep ${sweep}, ${placed.rings.length} rings, ${points.length} points, depth ${middle.toFixed(4)}) misses its outline in the ${view} by ${(miss * 1000).toFixed(2)} mm`);
  return { points, solid };
}
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;

/** 🧷️ Applies one op. */
export function applyOp(asset: any, o: any): string {
  const shapesOf = (scale: string, view: string): any[] => asset.representations[scale].geometry[view];
  const pick = (scale: string, view: string, id: string, bone?: string): any => shapesOf(scale, view).find((s) => s.id === id && (bone === undefined || s.bone === bone));
  if (o.op === "loft") {
    const solid = (asset.volumes[o.scale].body as any[]).find((b) => b.id === o.solid && (o.bone === undefined || b.bone === o.bone));
    if (solid === undefined) throw new Error(`no body solid "${o.solid}" at 1:${o.scale}`);
    const sections = sectionsOf(solid);
    const id = o.id ?? o.solid;
    const did: string[] = [];
    for (const view of o.views ?? VIEWS) {
      const list = shapesOf(o.scale, view);
      const at = list.findIndex((s) => s.id === id);
      const like = at >= 0 ? list[at] : (pick(o.scale, view, o.like ?? id) ?? VIEWS.map((other) => pick(o.scale, other, o.like ?? id)).find((s) => s !== undefined));
      if (like === undefined) throw new Error(`1:${o.scale} ${view} draws no "${id}" and no "${o.like}" to paint it like`);
      const shape: any = { kind: "loft", id, bone: solid.bone };
      for (const k of PAINT) if (like[k] !== undefined) shape[k] = like[k];
      shape.filled = true;
      if (at < 0 && like.material !== solid.material) { shape.material = solid.material; shape.tone = solid.tone; delete shape.hatch; }
      if (at < 0) {
        if (o.z?.[view] === undefined && pick(o.scale, view, o.like ?? id) === undefined) throw new Error(`1:${o.scale} ${view} draws no "${o.like}": give the new "${id}" its z there`);
        shape.z = o.z?.[view] ?? r6(like.z + (o.dz ?? -0.0005));
      }
      else if (o.z?.[view] !== undefined) shape.z = o.z[view];
      shape.sections = sections;
      if (solid.weights !== undefined) shape.weights = structuredClone(solid.weights);
      if (at >= 0) { const same = JSON.stringify(list[at]) === JSON.stringify(shape); list[at] = shape; did.push(`${view} ${same ? "same" : `was ${like.kind}${like.solid ? `/${like.solid.kind}` : ""}@${like.bone}`}`); }
      else { const after = list.findIndex((s) => s.id === o.like); list.splice(after < 0 ? list.length : after + 1, 0, shape); did.push(`${view} new z ${shape.z}`); }
    }
    return (`loft 1:${o.scale} ${id} <- ${solid.kind} ${solid.id}@${solid.bone} (${sections.length} sections): ${did.join(", ")}`);
  } else if (o.op === "trace") {
    const body = asset.volumes[o.scale].body as any[];
    const first = body.find((b) => b.id === o.solids[0]);
    if (first === undefined) throw new Error(`no body solid "${o.solids[0]}" at 1:${o.scale}`);
    const id = o.id ?? o.solids[0];
    const bone = o.bone ?? first.bone;
    const list = shapesOf(o.scale, o.view);
    const at = list.findIndex((s) => s.id === id);
    const like = at >= 0 ? list[at] : (pick(o.scale, o.view, o.like ?? id) ?? VIEWS.map((other) => pick(o.scale, other, o.like ?? id)).find((s) => s !== undefined));
    if (like === undefined) throw new Error(`1:${o.scale} ${o.view} draws no "${id}" and no "${o.like}" to paint it like`);
    const shape: any = { kind: "poly", id, bone };
    for (const k of PAINT) if (like[k] !== undefined) shape[k] = like[k];
    shape.filled = true;
    if (at < 0 && like.material !== first.material) { shape.material = first.material; shape.tone = first.tone; delete shape.hatch; }
    if (o.z !== undefined) shape.z = o.z;
    else if (at < 0) {
      if (pick(o.scale, o.view, o.like ?? id) === undefined) throw new Error(`1:${o.scale} ${o.view} draws no "${o.like}": give the new "${id}" its z there`);
      shape.z = r6(like.z + (o.dz ?? -0.0005));
    }
    shape.points = [[0, 0], [0.1, 0], [0, 0.1]];
    shape.closed = true;
    if (at >= 0) list[at] = shape; else list.splice(list.findIndex((s) => s.id === o.like) + 1 || list.length, 0, shape);
    try {
      const target = outlineOf(asset, o.scale, o.view, o.solids);
      const plate = plateFor(asset, o.scale, o.view, shape, target, o.solids);
      shape.points = plate.points;
      shape.solid = plate.solid;
    } catch (error) {
      if (at >= 0) list[at] = like; else list.splice(list.indexOf(shape), 1);
      throw error;
    }
    return `trace 1:${o.scale} ${o.view} ${id}@${bone} <- ${o.solids.join(" + ")} (${shape.points.length} points): ${at >= 0 ? `was ${like.kind}${like.solid ? `/${like.solid.kind}` : ""}@${like.bone}` : `new z ${shape.z}`}`;
  } else if (o.op === "discs") {
    const solid = (asset.volumes[o.scale].body as any[]).find((b) => b.id === o.solid);
    if (solid?.kind !== "revolve" || Math.abs(solid.axis[2]) !== 1 || solid.transform !== undefined || solid.repeat !== undefined) throw new Error(`"${o.solid}" at 1:${o.scale} is no plain body of revolution about the lateral axis of its bone`);
    const id = o.id ?? o.solid;
    const base = ((restFrames(asset.rig) as any)[solid.bone].frame.o as V)[2] + (solid.origin?.[2] ?? 0);
    const step = (featureOf(Number(o.scale)) as number) / 4;
    const lengths: { from: number; to: number; r: number }[] = [];
    const profile = solid.profile as [number, number][];
    for (let i = 0; i + 1 < profile.length; i++) {
      const [[a0, r0], [a1, r1]] = [profile[i]!, profile[i + 1]!];
      if (a0 === a1) continue;
      const parts = Math.min(4, Math.max(1, Math.ceil(Math.abs(r1 - r0) / step)));
      for (let k = 0; k < parts; k++) {
        const piece = { from: a0 + ((a1 - a0) * k) / parts, to: a0 + ((a1 - a0) * (k + 1)) / parts, r: r0 + ((r1 - r0) * (k + 0.5)) / parts };
        const last = lengths[lengths.length - 1];
        if (piece.r <= 0) continue;
        if (last !== undefined && Math.abs(last.r - piece.r) < 1e-9 && Math.abs(last.to - piece.from) < 1e-9) last.to = piece.to; else lengths.push(piece);
      }
    }
    const did: string[] = [];
    for (const view of o.views ?? VIEWS) {
      const list = shapesOf(o.scale, view);
      const mine = (q: any): boolean => q.id === id || (typeof q.id === "string" && q.id.startsWith(`${id}-disc-`));
      const at = list.findIndex(mine);
      const like = at >= 0 ? list[at] : VIEWS.map((other) => shapesOf(o.scale, other).find(mine)).find((q) => q !== undefined);
      if (like === undefined) throw new Error(`no view of 1:${o.scale} draws "${id}" to paint the discs like`);
      const z = o.z?.[view] ?? (at >= 0 ? (like.id === id ? like.z : r6(like.z - Number(like.id.slice(id.length + 6)) * 0.0001)) : undefined);
      if (z === undefined) throw new Error(`1:${o.scale} ${view} draws no "${id}": give its discs their z there`);
      const discs = lengths.map((piece, k) => {
        const shape: any = { kind: "poly", id: `${id}-disc-${k}`, bone: solid.bone };
        for (const key of PAINT) if (like[key] !== undefined) shape[key] = like[key];
        shape.filled = true;
        shape.z = r6(z + k * 0.0001);
        shape.points = Array.from({ length: 32 }, (_, j) => [r5((solid.origin?.[0] ?? 0) + piece.r * Math.cos((Math.PI * j) / 16)), r5((solid.origin?.[1] ?? 0) + piece.r * Math.sin((Math.PI * j) / 16))]);
        shape.closed = true;
        shape.solid = { kind: "extruded", sweep: "w", z0: r6(base + solid.axis[2] * (solid.axis[2] > 0 ? piece.from : piece.to)), z1: r6(base + solid.axis[2] * (solid.axis[2] > 0 ? piece.to : piece.from)) };
        return shape;
      });
      const kept = list.filter((q) => !mine(q));
      list.splice(0, list.length, ...kept.slice(0, at >= 0 ? at : kept.length), ...discs, ...kept.slice(at >= 0 ? at : kept.length));
      did.push(`${view} ${at >= 0 ? "in place" : "new"}`);
    }
    return `discs 1:${o.scale} ${id} <- revolve ${solid.id}@${solid.bone}: ${lengths.length} lengths (${lengths.map((l) => `${(l.r * 1000).toFixed(0)}`).join(", ")} mm radius); ${did.join(", ")}`;
  } else if (o.op === "set") {
    const shape = pick(o.scale, o.view, o.id, o.bone);
    if (shape === undefined) throw new Error(`1:${o.scale} ${o.view} has no shape "${o.id}"`);
    for (const [k, v] of Object.entries(o.set)) if (v === null) delete shape[k]; else shape[k] = v;
    return (`set 1:${o.scale} ${o.view} ${o.id}: ${Object.keys(o.set).join(", ")}`);
  } else if (o.op === "remove") {
    const list = shapesOf(o.scale, o.view);
    const at = list.findIndex((s) => s.id === o.id && (o.bone === undefined || s.bone === o.bone));
    if (at >= 0) list.splice(at, 1);
    return (`remove 1:${o.scale} ${o.view} ${o.id}: ${at >= 0 ? "removed" : "absent"}`);
  } else if (o.op === "add") {
    const list = shapesOf(o.scale, o.view);
    const at = list.findIndex((s) => s.id === o.shape.id);
    if (at >= 0) list[at] = o.shape; else list.splice(list.findIndex((s) => s.id === o.after) + 1 || list.length, 0, o.shape);
    return (`add 1:${o.scale} ${o.view} ${o.shape.id}: ${at >= 0 ? "replaced" : "added"}`);
  } else if (o.op === "note") {
    const decisions = asset.representations[o.scale].decisions;
    if (!decisions[o.key].en.includes(o.en)) decisions[o.key] = { en: `${decisions[o.key].en} ${o.en}`, de: `${decisions[o.key].de} ${o.de}` };
    return (`note 1:${o.scale} ${o.key}`);
  } else throw new Error(`unknown op "${o.op}"`);
}
