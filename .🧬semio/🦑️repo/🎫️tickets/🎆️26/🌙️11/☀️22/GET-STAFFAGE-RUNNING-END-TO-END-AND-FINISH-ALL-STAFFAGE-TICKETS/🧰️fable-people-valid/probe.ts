/** 🔬️ Where solids of a person stand in the default pose and what they touch: `bun probe.ts <asset document json> <scale> <body|structure> <id>…` prints per named solid its world box (metres, x ahead, y up, z lateral), the frame of its bone (origin and the three axes in world) and the five nearest other parts of the list with the exact surface gap; `rear:<id>:<y0>:<y1>` prints per 20 mm of height the rearmost vertex of the body and of the named part (who sticks out of the back); `bridge:<a>:<b>:<bone>` prints the two closest surface points of the parts `a` and `b` (vertices of one against the triangles of the other) in world metres and in the frame of the bone, the ends of a joint or grip solid between them; without ids it prints the groups of touching parts apart from the largest with the gap of each to the rest (the measure of `volumes-connected`); with JOINTS=1 each group is printed as the `joint(…)` line of `parts.py` that would bridge it, to be read, named and kept or replaced by hand.
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VOLUME_LIMITS, featureOf, groupGap, partGap, partsOf, solidsOf, touchingGroups } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [file, scaleText, list, ...ids] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const d = Number(scaleText);
const state = evaluate(asset, { kind: "pose", pose: process.env.POSE ?? asset.presentation.defaultPose }, asset.representations[`${d}`]?.status === "authored" ? { kind: "scale", scale: { denominator: d } } : undefined);
const volume = asset.volumes[`${d}`];
const body = worldSolids(asset, state.bones, d, "body");
const worlds = list === "body" ? body : worldSolids(asset, state.bones, d, list as "structure", body);
const solids = solidsOf(volume, list as "body");
const parts = partsOf(worlds, solids.map((solid: { repeat?: { count?: number } }) => solid.repeat?.count ?? 1));
const feature = featureOf(d);
const tolerance = VOLUME_LIMITS.connectedToleranceFeatures * feature;
const f = (n: number): string => (n * 1000).toFixed(1);
const box = (p: { min: readonly number[]; max: readonly number[] }): string => `x ${f(p.min[0]!)}…${f(p.max[0]!)} y ${f(p.min[1]!)}…${f(p.max[1]!)} z ${f(p.min[2]!)}…${f(p.max[2]!)}`;
console.log(`1:${d} ${list}: ${parts.length} parts, feature ${f(feature)} mm, tolerance ${f(tolerance)} mm`);

type V = readonly [number, number, number];
const sub = (a: V, b: V): V => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: V, b: V): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const at = (p: { positions: Float64Array }, i: number): V => [p.positions[3 * i]!, p.positions[3 * i + 1]!, p.positions[3 * i + 2]!];
/** 📐️ The point of the triangle `a b c` nearest to `p` (Ericson, Real-Time Collision Detection 5.1.5). */
function nearestOnTriangle(p: V, a: V, b: V, c: V): V {
  const [ab, ac, ap] = [sub(b, a), sub(c, a), sub(p, a)];
  const [d1, d2] = [dot(ab, ap), dot(ac, ap)];
  if (d1 <= 0 && d2 <= 0) return a;
  const bp = sub(p, b);
  const [d3, d4] = [dot(ab, bp), dot(ac, bp)];
  if (d3 >= 0 && d4 <= d3) return b;
  const vc = d1 * d4 - d3 * d2;
  if (vc <= 0 && d1 >= 0 && d3 <= 0) { const t = d1 / (d1 - d3); return [a[0] + t * ab[0], a[1] + t * ab[1], a[2] + t * ab[2]]; }
  const cp = sub(p, c);
  const [d5, d6] = [dot(ab, cp), dot(ac, cp)];
  if (d6 >= 0 && d5 <= d6) return c;
  const vb = d5 * d2 - d1 * d6;
  if (vb <= 0 && d2 >= 0 && d6 <= 0) { const t = d2 / (d2 - d6); return [a[0] + t * ac[0], a[1] + t * ac[1], a[2] + t * ac[2]]; }
  const va = d3 * d6 - d5 * d4;
  if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) { const t = (d4 - d3) / (d4 - d3 + (d5 - d6)); return [b[0] + t * (c[0] - b[0]), b[1] + t * (c[1] - b[1]), b[2] + t * (c[2] - b[2])]; }
  const [v, w] = [vb / (va + vb + vc), vc / (va + vb + vc)];
  return [a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w];
}
function closest(a: { positions: Float64Array; indices: Uint32Array }, b: { positions: Float64Array; indices: Uint32Array }): { d: number; p: V; q: V } {
  let best = { d: Infinity, p: [0, 0, 0] as V, q: [0, 0, 0] as V };
  for (let i = 0; i < a.positions.length / 3; i++) {
    const p = at(a, i);
    for (let t = 0; t < b.indices.length; t += 3) {
      const q = nearestOnTriangle(p, at(b, b.indices[t]!), at(b, b.indices[t + 1]!), at(b, b.indices[t + 2]!));
      const e = sub(p, q);
      const d = Math.sqrt(dot(e, e));
      if (d < best.d) best = { d, p, q };
    }
  }
  return best;
}

type Axis = { x: number; y: number; z?: number };
const vec = (k: Axis): V => [k.x, k.y, k.z ?? 0];
const localIn = (bone: string, point: V): string => { const frame = state.bones[bone]!.frame as unknown as { o: Axis; u: Axis; v: Axis; w: Axis }; const e = sub(point, vec(frame.o)); return `[${[frame.u, frame.v, frame.w].map((axis) => dot(e, vec(axis)).toFixed(5)).join(", ")}]`; };
const boneOf = (part: { solid: number }): string => (solids[part.solid] as { bone: string }).bone;
if (ids.length === 0) {
  const groups = touchingGroups(parts, tolerance);
  const sizes = new Map<number, number>();
  for (const g of groups.group) sizes.set(g, (sizes.get(g) ?? 0) + 1);
  const largest = [...sizes].sort((a, b) => b[1] - a[1])[0]![0];
  for (const [g] of sizes) {
    if (g === largest) continue;
    const own = parts.filter((_, i) => groups.group[i] === g);
    const gap = groupGap(parts, groups, g, 6 * feature);
    console.log(`group ${g}: ${[...new Set(own.map((p) => p.id))].slice(0, 12).join(", ")}${own.length > 12 ? ` (+${own.length - 12})` : ""} | gap ${f(gap.gapM)} mm to ${parts[gap.nearest]?.id} | lowest y ${f(Math.min(...own.map((p) => p.min[1])))} mm`);
    const there = parts[gap.nearest];
    if (there === undefined) continue;
    const here = own.map((p) => ({ p, gap: partGap(p, there, 6 * feature) })).sort((a, b) => a.gap - b.gap)[0]!.p;
    const [one, two] = [closest(here, there), closest(there, here)];
    const [p, q] = one.d <= two.d ? [one.p, one.q] : [two.q, two.p];
    if (process.env.JOINTS === "1") console.log(`    joint(doc, ${d}, "joint-${here.id}-${there.id}", "${boneOf(here)}", ${localIn(boneOf(here), q)}, ${localIn(boneOf(here), p)}, R${d})  # ${f(gap.gapM)} mm, ${own.length} part(s), lowest ${f(Math.min(...own.map((x) => x.min[1])))}`);
    else console.log(`   ${here.id} (bone ${boneOf(here)}) -> ${there.id} (bone ${boneOf(there)}): in ${boneOf(here)} ${localIn(boneOf(here), p)} -> ${localIn(boneOf(here), q)}; in ${boneOf(there)} ${localIn(boneOf(there), p)} -> ${localIn(boneOf(there), q)}`);
  }
}

for (const id of ids) {
  if (id.startsWith("bridge:")) {
    const [, a, b, bone] = id.split(":");
    const [pa, pb, frame] = [parts.find((p) => p.id === a)!, parts.find((p) => p.id === b)!, state.bones[bone!]!.frame as unknown as { o: { x: number; y: number; z?: number }; u: { x: number; y: number; z?: number }; v: { x: number; y: number; z?: number }; w: { x: number; y: number; z?: number } }];
    const [one, two] = [closest(pa, pb), closest(pb, pa)];
    const [p, q] = one.d <= two.d ? [one.p, one.q] : [two.q, two.p];
    const vec = (k: { x: number; y: number; z?: number }): V => [k.x, k.y, k.z ?? 0];
    const local = (point: V): string => { const e = sub(point, vec(frame.o)); return `[${[frame.u, frame.v, frame.w].map((axis) => dot(e, vec(axis)).toFixed(5)).join(", ")}]`; };
    console.log(`${id}: ${f(Math.min(one.d, two.d))} mm; on ${a} world [${p.map((n) => n.toFixed(4)).join(", ")}] local ${local(p)}; on ${b} world [${q.map((n) => n.toFixed(4)).join(", ")}] local ${local(q)}`);
    continue;
  }
  if (id.startsWith("rear:")) {
    const [, name, lo, hi] = id.split(":");
    const bodyParts = partsOf(body, solidsOf(volume, "body").map((solid: { repeat?: { count?: number } }) => solid.repeat?.count ?? 1));
    const edge = (group: readonly { id: string; positions: Float64Array }[], y0: number, y1: number): string => {
      let best = { x: Infinity, id: "" };
      for (const part of group) for (let i = 0; i < part.positions.length / 3; i++) { const q = at(part, i); if (q[1] >= y0 && q[1] < y1 && q[0] < best.x) best = { x: q[0], id: part.id }; }
      return best.id === "" ? "-" : `${f(best.x)} ${best.id}`;
    };
    for (let y = Number(lo); y < Number(hi); y += 0.02) console.log(`y ${f(y)}…${f(y + 0.02)}: body rear ${edge(bodyParts as never, y, y + 0.02)} | ${name} rear ${edge(parts.filter((part) => part.id === name) as never, y, y + 0.02)}`);
    continue;
  }
  if (id.startsWith("bone:")) {
    const b = state.bones[id.slice(5)];
    console.log(id, b === undefined ? "missing" : JSON.stringify({ ...(b.frame as object), tip: b.tip, ...(process.env.IN === undefined ? {} : { tipIn: localIn(process.env.IN, vec(b.tip as never)), originIn: localIn(process.env.IN, vec((b.frame as { o: never }).o)) }) }, (_, v) => (typeof v === "number" ? Number(v.toFixed(4)) : v)));
    continue;
  }
  for (const part of parts.filter((p) => p.id === id)) {
    const solid = solids[part.solid] as { bone: string };
    console.log(`${id} (bone ${solid.bone}, copy ${part.copy}): ${box(part)}`);
    const near = parts.filter((p) => p !== part).map((p) => ({ p, gap: partGap(part, p, 6 * feature) })).sort((a, b) => a.gap - b.gap).slice(0, 5);
    for (const n of near) console.log(`   ${f(n.gap)} mm from ${n.p.id}: ${box(n.p)}`);
  }
}
