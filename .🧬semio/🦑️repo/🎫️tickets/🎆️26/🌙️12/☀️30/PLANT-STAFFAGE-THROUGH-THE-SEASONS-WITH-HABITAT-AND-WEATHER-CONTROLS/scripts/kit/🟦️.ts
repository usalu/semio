/** 🧰️ Season kit: authors the parts of a season file (`🍂️season/🔣️.json`) from the asset file of a plant, in the bone-local frames of its rig.
 *
 * Everything is computed in the world rest frame (x ahead, y up, z left, metres) and written in the frame of the bone that carries it. Every number that varies comes from {@link rnd}, a hash of a text key: no clock, no `Math.random`, and a twig keeps its shape when a neighbour is added or a scale drops an order.
 *
 * Reading: {@link readPlant}. Wood: {@link grow}, {@link ends}, {@link twigSolids}. Places: {@link tips}, {@link nodes}, {@link take}. Organs: {@link buds}, {@link catkins}, {@link blossom}, {@link fruit}, {@link leaves}. Ground and weather: {@link litter}, {@link snow}. Herbs, grasses, vines: {@link culms}, {@link stubs}, {@link shoots}, {@link rosette}, {@link vine}. File: {@link calendar}, {@link stage}, {@link part}, {@link look}, {@link tint}, {@link writeSeason}, {@link census}.
 *
 * @see ../../modelling-guide.md — how to use it
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts — the contract
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import type { Asset, Material, Quaternion, ScaleDenominator, ShapeRole, Slug, Text, Vector2, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Course, Look, Part, PartScale, Season, SeasonDocument, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { tableOf } from "../r7/palette.ts";
import { restFrames } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

//#region 🧮️ Vectors and chance
/** 📍️ A point or direction of the world rest frame: [ahead, up, left]. */
export type Vec = readonly [number, number, number];
/** ⬆️ Against gravity. */
export const UP: Vec = [0, 1, 0];
/** ⬇️ With gravity. */
export const DOWN: Vec = [0, -1, 0];
/** 🌻️ The golden angle of spiral phyllotaxis, radians. */
export const GOLDEN = Math.PI * (3 - Math.sqrt(5));
export const add = (a: Vec, b: Vec): Vec => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const mul = (a: Vec, s: number): Vec => [a[0] * s, a[1] * s, a[2] * s];
export const dot = (a: Vec, b: Vec): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: Vec, b: Vec): Vec => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const len = (a: Vec): number => Math.hypot(a[0], a[1], a[2]);
export const unit = (a: Vec): Vec => (len(a) < 1e-12 ? UP : mul(a, 1 / len(a)));
export const mix = (a: Vec, b: Vec, t: number): Vec => add(mul(a, 1 - t), mul(b, t));
export const rad = (deg: number): number => (deg * Math.PI) / 180;
const clamp = (x: number, lo = 0, hi = 1): number => Math.min(hi, Math.max(lo, x));

/** 🧭️ The unit vector square to `a` that leans most towards `hint`. */
export function square(a: Vec, hint: Vec = UP): Vec {
  const h = sub(hint, mul(a, dot(hint, a)));
  return len(h) > 1e-6 ? unit(h) : unit(cross(a, Math.abs(a[0]) < 0.9 ? [1, 0, 0] : [0, 0, 1]));
}

/** 🔄️ `v` turned by `angle` radians about the unit `axis` (Rodrigues). */
export function turn(v: Vec, axis: Vec, angle: number): Vec {
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  return add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1 - c)));
}

/** 🎲️ A number in [0, 1) from a text key (FNV-1a with an avalanche): the only source of variation in the kit. */
export function rnd(key: string): number {
  let h = 2166136261;
  for (let i = 0; i < key.length; i++) h = Math.imul(h ^ key.charCodeAt(i), 16777619);
  h = Math.imul(h ^ (h >>> 15), 2246822507);
  h = Math.imul(h ^ (h >>> 13), 3266489909);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
/** ↔️ A number in [-1, 1) from a text key. */
export const sway = (key: string): number => rnd(key) * 2 - 1;
//#endregion

//#region 🌳️ Reading a plant
/** 📏️ One of the four preset scales. */
export type Scale = ScaleDenominator;
export const SCALES: readonly Scale[] = [50, 100, 200, 500];
/** 🔬️ The smallest printable feature of a scale in metres (0.2 mm on paper, the default print profile the season check measures with): 10, 20, 40 and 100 mm. */
export const featureOf = (scale: Scale): number => (0.2 * scale) / 1000;
/** 🦴️ The rest frame of a bone in the world. */
export type Frame = { readonly o: Vec; readonly u: Vec; readonly v: Vec; readonly w: Vec };
/** 🪵️ A wood solid as an axis: its centre line in the world and the radius at every point. */
export type Wood = { readonly id: Slug; readonly bone: Slug; readonly material: Slug; readonly path: readonly Vec[]; readonly radii: readonly number[] };
/** 🍃️ A foliage solid as a crown mass: the ellipsoid around it (centre, unit axes and semi-axes in the world). */
export type Mass = { readonly id: Slug; readonly bone: Slug; readonly material: Slug; readonly centre: Vec; readonly axes: readonly [Vec, Vec, Vec]; readonly radii: Vec };
/** 🗂️ A plant at one scale. */
export type Level = { readonly scale: Scale; readonly featureM: number; readonly wood: readonly Wood[]; readonly masses: readonly Mass[]; readonly ids: ReadonlySet<Slug> };
/** 🌲️ A plant read for authoring: asset, rest frames, the levels of its authored scales and the crown as a whole (centre of the foliage, mean horizontal radius, lowest and highest foliage). */
export type Plant = { readonly id: Slug; readonly folder: string; readonly asset: Asset; readonly frames: Readonly<Record<Slug, Frame>>; readonly levels: Readonly<Record<Scale, Level>>; readonly crown: { readonly centre: Vec; readonly radius: number; readonly base: number; readonly top: number } };

/** 📁️ The staffage folder. */
export const STAFFAGE = process.env.STAFFAGE_DRAFT ?? resolve(import.meta.dirname, "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");

const spin = (q: Quaternion, v: Vec): Vec => {
  const u: Vec = [q[0], q[1], q[2]];
  const t = mul(cross(u, v), 2);
  return add(add(v, mul(t, q[3])), cross(u, t));
};

function ownPoints(solid: VolumeSolid): Vec[] {
  switch (solid.kind) {
    case "loft": return solid.sections.map((s) => s.at);
    case "capsule": return [solid.p0, solid.p1];
    case "polyhedron": return [...solid.vertices];
    case "ellipsoid": return [0, 1, 2].flatMap((i) => [-1, 1].map((s) => [0, 1, 2].map((j) => (i === j ? s * solid.radii[i]! : 0)) as unknown as Vec));
    case "box": return [-1, 1].flatMap((a) => [-1, 1].flatMap((b) => [-1, 1].map((c) => [(a * solid.size[0]) / 2, (b * solid.size[1]) / 2, (c * solid.size[2]) / 2] as Vec)));
    case "extrude": return [solid.from, solid.to].flatMap((d) => solid.profile.map(([a, b]) => (solid.plane === "xy" ? [a, b, d] : solid.plane === "yz" ? [d, a, b] : [b, d, a]) as Vec));
    case "revolve": {
      const axis = unit(solid.axis);
      const side = square(axis, [0, 0, 1]);
      return solid.profile.flatMap(([a, r]) => [0, 1, 2, 3].map((k) => add(add(solid.origin, mul(axis, a)), mul(turn(side, axis, (k * Math.PI) / 2), r * (k % 2 === 1 ? (solid.lateralScale ?? 1) : 1)))));
    }
  }
}

/** 🌍️ A point of a bone frame in the world. */
export const world = (frame: Frame, p: Vec): Vec => add(frame.o, add(mul(frame.u, p[0]), add(mul(frame.v, p[1]), mul(frame.w, p[2]))));
/** 🏠️ A world point in a bone frame. */
export const local = (frame: Frame, p: Vec): Vec => localDir(frame, sub(p, frame.o));
/** ➡️ A world direction in a bone frame. */
export const localDir = (frame: Frame, d: Vec): Vec => [dot(d, frame.u), dot(d, frame.v), dot(d, frame.w)];

function placed(solid: VolumeSolid, frame: Frame, p: Vec): Vec {
  const t = solid.transform;
  const s = t?.scale ?? [1, 1, 1];
  const scaled: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]];
  return world(frame, add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]));
}

function woodOf(solid: VolumeSolid, frame: Frame): Wood {
  const scale = Math.max(...(solid.transform?.scale ?? [1]));
  if (solid.kind === "loft") return { id: solid.id, bone: solid.bone, material: solid.material, path: solid.sections.map((s) => placed(solid, frame, s.at)), radii: solid.sections.map((s) => Math.max(s.rx, s.ry) * scale) };
  if (solid.kind === "capsule") return { id: solid.id, bone: solid.bone, material: solid.material, path: [placed(solid, frame, solid.p0), placed(solid, frame, solid.p1)], radii: [solid.r0 * scale, solid.r1 * scale] };
  const m = massOf(solid, frame);
  const k = m.radii[0] >= m.radii[1] && m.radii[0] >= m.radii[2] ? 0 : m.radii[1] >= m.radii[2] ? 1 : 2;
  const r = Math.max(...[0, 1, 2].filter((i) => i !== k).map((i) => m.radii[i]!));
  const ends = [add(m.centre, mul(m.axes[k]!, -m.radii[k]!)), add(m.centre, mul(m.axes[k]!, m.radii[k]!))].sort((a, b) => a[1] - b[1]);
  return { id: solid.id, bone: solid.bone, material: solid.material, path: ends, radii: [r, r] };
}

function massOf(solid: VolumeSolid, frame: Frame): Mass {
  const own = ownPoints(solid);
  const lo = [0, 1, 2].map((i) => Math.min(...own.map((p) => p[i]!)));
  const hi = [0, 1, 2].map((i) => Math.max(...own.map((p) => p[i]!)));
  const mid = [0, 1, 2].map((i) => (lo[i]! + hi[i]!) / 2) as unknown as Vec;
  const centre = placed(solid, frame, mid);
  const s = solid.transform?.scale ?? [1, 1, 1];
  const axes = [0, 1, 2].map((i) => unit(sub(placed(solid, frame, add(mid, [0, 1, 2].map((j) => (i === j ? 1 : 0)) as unknown as Vec)), centre))) as unknown as [Vec, Vec, Vec];
  return { id: solid.id, bone: solid.bone, material: solid.material, centre, axes, radii: [0, 1, 2].map((i) => Math.max(((hi[i]! - lo[i]!) / 2) * s[i]!, 1e-4)) as unknown as Vec };
}

/** 📖️ Reads `🗂️catalog/🌳️vegetation/<id>/🔣️.json`. `wood` and `foliage` name the materials of the two groups; absent, they are the materials of the thermal regions of kind `bark` and `foliage`. A wood solid becomes an axis, a foliage solid a crown mass; solids of other materials (blossom, fruit) are left to a tissue of the season file. */
export function readPlant(id: Slug, groups: { readonly wood?: readonly Slug[]; readonly foliage?: readonly Slug[] } = {}): Plant {
  const folder = join(STAFFAGE, "🗂️catalog/🌳️vegetation", id);
  const asset = (JSON.parse(readFileSync(join(folder, "🔣️.json"), "utf8")) as { asset: Asset }).asset;
  const regions = asset.thermal.regions as readonly { readonly kind: string; readonly material: Slug }[];
  const wood = new Set(groups.wood ?? regions.filter((r) => r.kind === "bark").map((r) => r.material));
  const foliage = new Set(groups.foliage ?? regions.filter((r) => r.kind === "foliage").map((r) => r.material));
  const frames = Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([bone, solved]) => [bone, solved.frame as Frame]));
  const levels = Object.fromEntries(SCALES.map((scale) => {
    const volume = asset.volumes[`${scale}`];
    const body = volume.status === "authored" ? volume.body : [];
    return [scale, { scale, featureM: featureOf(scale), wood: body.filter((s) => wood.has(s.material)).map((s) => woodOf(s, frames[s.bone]!)), masses: body.filter((s) => foliage.has(s.material)).map((s) => massOf(s, frames[s.bone]!)), ids: new Set(body.map((s) => s.id)) }];
  })) as unknown as Record<Scale, Level>;
  const masses = levels[50].masses.length > 0 ? levels[50].masses : SCALES.map((s) => levels[s].masses).find((m) => m.length > 0) ?? [];
  const centre = masses.length === 0 ? ([0, asset.dimensions.heightM / 2, 0] as Vec) : mul(masses.reduce((sum, m) => add(sum, m.centre), [0, 0, 0] as Vec), 1 / masses.length);
  const reach = (m: Mass): number => Math.hypot(m.centre[0] - centre[0], m.centre[2] - centre[2]) + Math.max(...m.radii) * 0.7;
  const tops = masses.map((m) => m.centre[1] + extentAlong(m, UP));
  const bases = masses.map((m) => m.centre[1] - extentAlong(m, UP));
  return { id, folder, asset, frames, levels, crown: { centre, radius: masses.length === 0 ? asset.dimensions.widthM / 2 : Math.max(...masses.map(reach)), base: Math.min(asset.dimensions.heightM, ...bases), top: Math.max(0, ...tops) } };
}

/** 📐️ How far a crown mass reaches from its centre along a unit direction (the support of its ellipsoid). */
export const extentAlong = (m: Mass, d: Vec): number => Math.hypot(...[0, 1, 2].map((i) => m.radii[i]! * dot(m.axes[i]!, d)));
/** 🎯️ Where a point lies in a crown mass: 0 at the centre, 1 on the surface. */
export const depthIn = (m: Mass, p: Vec): number => Math.hypot(...[0, 1, 2].map((i) => dot(sub(p, m.centre), m.axes[i]!) / m.radii[i]!));

/** 🚪️ The distance from `p` along the unit `d` to the surface of a crown mass scaled by `reach`; 0 when the ray never meets it. */
export function exit(m: Mass, p: Vec, d: Vec, reach = 1): number {
  const a = [0, 1, 2].map((i) => dot(sub(p, m.centre), m.axes[i]!) / (m.radii[i]! * reach));
  const b = [0, 1, 2].map((i) => dot(d, m.axes[i]!) / (m.radii[i]! * reach));
  const [qa, qb, qc] = [b[0]! ** 2 + b[1]! ** 2 + b[2]! ** 2, 2 * (a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!), a[0]! ** 2 + a[1]! ** 2 + a[2]! ** 2 - 1];
  const disc = qb * qb - 4 * qa * qc;
  return disc < 0 ? 0 : Math.max(0, (-qb + Math.sqrt(disc)) / (2 * qa));
}

/** 🌐️ The horizontal unit vector from the crown axis to a point: outwards, towards the light. */
export const outward = (plant: Plant, p: Vec): Vec => unit([p[0] - plant.crown.centre[0], 0, p[2] - plant.crown.centre[2]]);
/** ☀️ How exposed a point of the crown is, 0 deep inside to 1 at the outer top. */
export const exposure = (plant: Plant, p: Vec): number => clamp(0.55 * (Math.hypot(p[0] - plant.crown.centre[0], p[2] - plant.crown.centre[2]) / Math.max(plant.crown.radius, 1e-6)) + 0.45 * ((p[1] - plant.crown.base) / Math.max(plant.crown.top - plant.crown.base, 1e-6)));
//#endregion

//#region ✍️ Writing solids
/** 🎨️ What every authored solid needs besides its geometry. `tone` is the grey of the line views (0 black, 1 white). */
export type Dress = { readonly material: Slug; readonly tone: number; readonly prefix: string; readonly role?: ShapeRole };

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: Vec): [number, number, number] => [q4(p[0]), q4(p[1]), q4(p[2])];
const pad = (n: number): string => String(n).padStart(3, "0");
const base = (dress: Dress, bone: Slug, n: number) => ({ id: `${dress.prefix}-${pad(n)}`, bone, material: dress.material, role: dress.role ?? ("body" as const), tone: dress.tone });

/** 🧭️ The quaternion that lays the own axes of a solid (x, y, z) along the world directions `x`, `y` made square to it, and their cross product, written in the frame of a bone. */
export function facing(frame: Frame, x: Vec, y: Vec = UP): Quaternion {
  const c0 = unit(x);
  const c1 = square(c0, y);
  const [a, b, c] = [localDir(frame, c0), localDir(frame, c1), localDir(frame, cross(c0, c1))];
  const trace = a[0] + b[1] + c[2];
  let q: [number, number, number, number];
  if (trace > 0) { const s = Math.sqrt(trace + 1) * 2; q = [(b[2] - c[1]) / s, (c[0] - a[2]) / s, (a[1] - b[0]) / s, s / 4]; }
  else if (a[0] > b[1] && a[0] > c[2]) { const s = Math.sqrt(1 + a[0] - b[1] - c[2]) * 2; q = [s / 4, (b[0] + a[1]) / s, (c[0] + a[2]) / s, (b[2] - c[1]) / s]; }
  else if (b[1] > c[2]) { const s = Math.sqrt(1 + b[1] - a[0] - c[2]) * 2; q = [(b[0] + a[1]) / s, s / 4, (c[1] + b[2]) / s, (c[0] - a[2]) / s]; }
  else { const s = Math.sqrt(1 + c[2] - a[0] - b[1]) * 2; q = [(c[0] + a[2]) / s, (c[1] + b[2]) / s, s / 4, (a[1] - b[0]) / s]; }
  const n = Math.hypot(...q);
  return [q4(q[0] / n), q4(q[1] / n), q4(q[2] / n), q4(q[3] / n)];
}

/** 🔁️ `count` copies stepped about the world axis `axis` through the world point `origin` by `angle` radians and along it by `pitch` metres, written in the frame of a bone. */
export const stepped = (frame: Frame, count: number, origin: Vec, axis: Vec, angle: number, pitch = 0) => ({ count: Math.round(clamp(count, 1, 256)), rotationAxis: v4(localDir(frame, unit(axis))), rotationRad: q4(angle), origin: v4(local(frame, origin)), ...(pitch === 0 ? {} : { translation: v4(localDir(frame, mul(unit(axis), pitch))) }) });

const pathLength = (path: readonly Vec[]): number => path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);

/** 📍️ The point, direction and radius at the distance `s` along an axis. */
export function along(path: readonly Vec[], radii: readonly number[], s: number): { readonly p: Vec; readonly d: Vec; readonly r: number } {
  let left = Math.max(0, s);
  for (let i = 1; i < path.length; i++) {
    const step = len(sub(path[i]!, path[i - 1]!));
    if (left <= step || i === path.length - 1) { const t = step < 1e-9 ? 0 : clamp(left / step); return { p: mix(path[i - 1]!, path[i]!, t), d: unit(sub(path[i]!, path[i - 1]!)), r: radii[i - 1]! + (radii[i]! - radii[i - 1]!) * t }; }
    left -= step;
  }
  return { p: path[0]!, d: UP, r: radii[0]! };
}

/** 🧵️ An axis as one solid on a bone: a capsule between two points, a round loft through more; declared `slender` (and then drawn as an outline) only when it is thinner than the finest printable feature, 10 mm, and twenty times as long. */
export function axisSolid(plant: Plant, bone: Slug, path: readonly Vec[], radii: readonly number[], dress: Dress, n: number): VolumeSolid {
  const frame = plant.frames[bone]!;
  const slender = 2 * Math.min(...radii) < 0.0099 && pathLength(path) >= 40 * Math.max(...radii) ? { slender: true } : {};
  if (path.length === 2) return { ...base(dress, bone, n), ...slender, kind: "capsule", p0: v4(local(frame, path[0]!)), p1: v4(local(frame, path[1]!)), r0: q4(radii[0]!), r1: q4(radii[1]!) };
  return { ...base(dress, bone, n), ...slender, kind: "loft", sections: path.map((p, i) => ({ at: v4(local(frame, p)), rx: q4(radii[i]!), ry: q4(radii[i]!) })), capStart: true, capEnd: true };
}

/** 🥚️ An ellipsoid on a bone: centre, long axis `x`, the side `y` leans to, and the three semi-axes; a `sheet` when its thinnest semi-axis is under half a feature and twenty times under the middle one. */
export function blob(plant: Plant, bone: Slug, centre: Vec, x: Vec, y: Vec, radii: Vec, dress: Dress, n: number): VolumeSolid {
  const frame = plant.frames[bone]!;
  const sorted = [...radii].sort((a, b) => a - b);
  const round = Math.abs(radii[0] - radii[1]) < 1e-6 && Math.abs(radii[1] - radii[2]) < 1e-6;
  return { ...base(dress, bone, n), ...(sorted[0]! * 20 <= sorted[1]! ? { sheet: true } : {}), kind: "ellipsoid", radii: v4(radii), transform: { translation: v4(local(frame, centre)), ...(round ? {} : { rotation: facing(frame, x, y) }) } };
}
//#endregion

//#region 🌿️ Branching
/** 🌱️ How a species fills its crown with wood, by space colonisation: attraction points are spread evenly through the union of the crown masses, the wood of the asset is the start, and branches grow in small steps towards the points near them until every point is reached. The bare crown therefore has the outline of the leafed one, fills evenly, and every limb runs on beyond its end. Lengths in metres.
 * Space: `spacingM` between attraction points (the density: the smaller, the finer the branching), `hollow` the exposure (0..1, see {@link exposure}) below which the crown holds no points (a hollow interior), `reach` how near the mass surfaces the points come (default 0.95).
 * Growth: `stepM` the length of a step, `reachM` how far a point attracts (default 6 steps; larger lets far masses be reached, too large makes branches run along the crown surface), `killM` how near a branch satisfies a point (default 1.6 steps: the larger, the sparser), `inertia` how much a branch keeps its direction (default 0.6), `light` the pull to the sky at every step (negative hangs), `hostRadiusM` the thickest wood that still sprouts. A point is served only by a node that sees it within `coneDeg` (60) of its heading; a branch turns at most `turnDeg` (25) a metre in its first metre and 2.4 times that later, a fork leaves at most `forkDeg` (50) off its parent: nothing turns back or runs across the crown; a point that is not reached in the time its distance takes is given up, and no path runs further than `maxLengthM` from the wood it left.
 * Thickness, top-down from the wood that exists: the branch that continues a limb end starts at `leaderShare` (0.85) of the end radius, a lateral at `lateralShare` (0.5) of the local radius but no thicker than its length over `slender` (45, length over base diameter); each tapers over its whole length to `tipRadiusM`, the shoot end (never under `minRadiusM`, default half the printable feature).
 * Form: `tip` and `tipLift` bend the outer `tipShare` of every branch (`upturned` ash, `weeping` willow, `arching`, `straight`) by that share of its length. `lofts` is the budget of solids, the longest branches first; `minLengthM` drops shorter ones; `sections` the stations of a loft (4 to 8 by length when absent).
 * @see http://algorithmicbotany.org/papers/colonization.egwnp2007.html — Runions, Lane, Prusinkiewicz (2007), Modeling Trees with a Space Colonization Algorithm */
export type Habit = {
  readonly seed: string;
  readonly spacingM: number;
  readonly hollow?: number;
  readonly reach?: number;
  readonly stepM: number;
  readonly reachM?: number;
  readonly killM?: number;
  readonly inertia?: number;
  readonly light: number;
  readonly hostRadiusM: number;
  readonly tipRadiusM: number;
  readonly minRadiusM?: number;
  readonly maxLengthM?: number;
  readonly leaderShare?: number;
  readonly lateralShare?: number;
  readonly slender?: number;
  readonly coneDeg?: number;
  readonly turnDeg?: number;
  readonly forkDeg?: number;
  readonly tip: "straight" | "upturned" | "arching" | "weeping";
  readonly tipLift?: number;
  readonly tipShare?: number;
  readonly lofts: number;
  readonly minLengthM: number;
  readonly sections?: number;
};

/** 🌿️ A grown branch from its fork to its tip: its order beyond the wood of the asset (1 leaves the wood), the smooth centre line with the radius at every station, the bone that carries it (that of the wood it descends from), its length, and the key its chance comes from. */
export type Twig = { readonly key: string; readonly bone: Slug; readonly order: number; readonly path: readonly Vec[]; readonly radii: readonly number[]; readonly lengthM: number };

const tapered = (r0: number, r1: number, sections: number): number[] => Array.from({ length: sections + 1 }, (_, i) => r0 + (r1 - r0) * (i / sections) ** 0.8);

/** 〰️ `count + 1` points evenly along the Catmull-Rom curve through `points`, with the values of `values` carried along. */
export function smooth(points: readonly Vec[], values: readonly number[], count: number): { readonly path: Vec[]; readonly values: number[] } {
  const at = (i: number): Vec => points[Math.min(points.length - 1, Math.max(0, i))]!;
  const fine: { p: Vec; v: number }[] = [];
  for (let i = 0; i < points.length - 1; i++) for (let k = 0; k < 6; k++) {
    const t = k / 6;
    const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    const p = [0, 1, 2].map((j) => 0.5 * (2 * b[j]! + (c[j]! - a[j]!) * t + (2 * a[j]! - 5 * b[j]! + 4 * c[j]! - d[j]!) * t * t + (3 * b[j]! - a[j]! - 3 * c[j]! + d[j]!) * t * t * t)) as unknown as Vec;
    fine.push({ p, v: values[i]! + (values[i + 1]! - values[i]!) * t });
  }
  fine.push({ p: at(points.length - 1), v: values[values.length - 1]! });
  const total = pathLength(fine.map((f) => f.p));
  const out = { path: [] as Vec[], values: [] as number[] };
  let [k, run] = [0, 0];
  for (let i = 0; i <= count; i++) {
    const want = (total * i) / count;
    while (k < fine.length - 2 && run + len(sub(fine[k + 1]!.p, fine[k]!.p)) < want) run += len(sub(fine[k + 1]!.p, fine[k]!.p)), k++;
    const step = len(sub(fine[k + 1]!.p, fine[k]!.p));
    const t = step < 1e-9 ? 0 : clamp((want - run) / step);
    out.path.push(mix(fine[k]!.p, fine[k + 1]!.p, t));
    out.values.push(fine[k]!.v + (fine[k + 1]!.v - fine[k]!.v) * t);
  }
  return out;
}

function lifted(path: readonly Vec[], habit: Pick<Habit, "tip" | "tipLift" | "tipShare">, lengthM: number): Vec[] {
  const share = habit.tipShare ?? 0.4;
  const lift = (habit.tipLift ?? 0.12) * lengthM;
  return path.map((p, i) => {
    const t = i / (path.length - 1);
    const late = clamp((t - (1 - share)) / share);
    return add(p, mul(UP, lift * (habit.tip === "upturned" ? late * late : habit.tip === "arching" ? -t * t : habit.tip === "weeping" ? -2 * t * t : 0)));
  });
}

/** 🌳️ Grows the wood of a species from the wood of the asset through its crown masses at one scale, by the {@link Habit}. `from` chooses the wood that may sprout and count as present (leave out the asset's own straight shoots when a tissue hides them), `masses` the crown masses to fill. Returns the branches, longest first, each one smooth tapered axis that starts inside its parent: a branch is finished after its parent and carried along by what smoothing and the bent tip moved the parent at its fork, and its first station is the fork itself (a branch that leaves the end of a limb begins 10 cm back inside it, because the end of a limb read from a mesh is only near its true tip), so that no branch is left hanging beside the wood it grew from. */
export function grow(plant: Plant, scale: Scale, habit: Habit, options: { readonly from?: (wood: Wood) => boolean; readonly masses?: (mass: Mass) => boolean } = {}): Twig[] {
  const level = plant.levels[scale];
  const minR = habit.minRadiusM ?? level.featureM / 2;
  const [step, kill, inertia] = [habit.stepM, habit.killM ?? habit.stepM * 1.6, habit.inertia ?? 0.6];
  const reachM = habit.reachM ?? step * 6;
  const cone = Math.cos(rad(habit.coneDeg ?? 60));
  const bent = (from: Vec, to: Vec, most: number): Vec => {
    const angle = Math.acos(clamp(dot(from, to), -1, 1));
    return angle <= most ? to : unit(add(mul(from, Math.sin(angle - most) / Math.sin(angle)), mul(to, Math.sin(most) / Math.sin(angle))));
  };
  const masses = level.masses.filter(options.masses ?? (() => true));
  const points: Vec[] = [];
  masses.forEach((m, k) => {
    const count = Math.ceil(((4 / 3) * Math.PI * m.radii[0] * m.radii[1] * m.radii[2]) / habit.spacingM ** 3);
    for (let i = 0; i < count; i++) {
      const key = `${habit.seed}/${m.id}/${i}`;
      const [z, phi, r] = [sway(`${key}/z`), rnd(`${key}/phi`) * 2 * Math.PI, Math.cbrt(rnd(`${key}/r`)) * (habit.reach ?? 0.95)];
      const ball: Vec = [Math.sqrt(1 - z * z) * Math.cos(phi) * r, Math.sqrt(1 - z * z) * Math.sin(phi) * r, z * r];
      const p = add(m.centre, add(mul(m.axes[0], ball[0] * m.radii[0]), add(mul(m.axes[1], ball[1] * m.radii[1]), mul(m.axes[2], ball[2] * m.radii[2]))));
      if (exposure(plant, p) >= (habit.hollow ?? 0) && !masses.slice(0, k).some((other) => depthIn(other, p) < 1)) points.push(p);
    }
  });
  type Node = { p: Vec; d: Vec; parent: number; wood: boolean; r: number; bone: Slug; kids: number[]; sprout: boolean; age: number };
  const nodes: Node[] = [];
  for (const w of level.wood.filter(options.from ?? (() => true))) {
    const total = pathLength(w.path);
    const count = Math.max(1, Math.round(total / step));
    for (let i = 0; i <= count; i++) {
      const at = along(w.path, w.radii, (total * i) / count);
      nodes.push({ p: at.p, d: at.d, parent: -1, wood: true, r: at.r, bone: w.bone, kids: [], sprout: at.r <= habit.hostRadiusM, age: 0 });
    }
  }
  const cell = Math.max(kill, step);
  const cellOf = (p: Vec): string => `${Math.floor(p[0] / cell)},${Math.floor(p[1] / cell)},${Math.floor(p[2] / cell)}`;
  const grid = new Map<string, number[]>();
  const enter = (i: number): void => void (grid.get(cellOf(nodes[i]!.p)) ?? grid.set(cellOf(nodes[i]!.p), []).get(cellOf(nodes[i]!.p))!).push(i);
  nodes.forEach((_, i) => enter(i));
  const near = (p: Vec, radius: number, sprouting: boolean): { i: number; d: number } | undefined => {
    let best: { i: number; d: number } | undefined;
    const span = Math.ceil(radius / cell);
    const [cx, cy, cz] = [Math.floor(p[0] / cell), Math.floor(p[1] / cell), Math.floor(p[2] / cell)];
    for (let ring = 0; ring <= span && (best === undefined || best.d > (ring - 1) * cell); ring++) for (let x = -ring; x <= ring; x++) for (let y = -ring; y <= ring; y++) for (let z = -ring; z <= ring; z++) {
      if (Math.max(Math.abs(x), Math.abs(y), Math.abs(z)) !== ring) continue;
      for (const i of grid.get(`${cx + x},${cy + y},${cz + z}`) ?? []) {
        if (sprouting && !nodes[i]!.sprout) continue;
        const d = len(sub(p, nodes[i]!.p));
        if (sprouting && d > 1e-9 && dot(sub(p, nodes[i]!.p), nodes[i]!.d) < d * cone) continue;
        if (d <= radius && (best === undefined || d < best.d)) best = { i, d };
      }
    }
    return best;
  };
  let open = points.filter((p) => near(p, kill, false) === undefined).map((p) => ({ p, rounds: 0 }));
  const patience = Math.ceil(reachM / step) + 3;
  for (let round = 0; round < 400 && open.length > 0; round++) {
    const pull = new Map<number, Vec>();
    for (const point of open) {
      const hit = near(point.p, reachM, true);
      if (hit === undefined || nodes[hit.i]!.age >= (habit.maxLengthM ?? Infinity)) continue;
      point.rounds++;
      pull.set(hit.i, add(pull.get(hit.i) ?? [0, 0, 0], unit(sub(point.p, nodes[hit.i]!.p))));
    }
    const first = nodes.length;
    for (const [i, sum] of [...pull].sort((a, b) => a[0] - b[0])) {
      const host = nodes[i]!;
      const tipOfWood = host.wood && nodes[i + 1]?.wood !== true;
      const wanted = unit(add(add(unit(sum), mul(host.d, inertia)), mul(UP, habit.light)));
      const forks = host.kids.length > 0 || (host.wood && !tipOfWood);
      const d = bent(host.d, wanted, rad(forks ? (habit.forkDeg ?? 50) : (host.age < 1 ? (habit.turnDeg ?? 25) : (habit.turnDeg ?? 25) * 2.4) * step));
      const p = add(host.p, mul(d, step));
      if (host.kids.some((k) => len(sub(nodes[k]!.p, p)) < step * 0.5)) continue;
      host.kids.push(nodes.length);
      nodes.push({ p, d, parent: i, wood: false, r: 0, bone: host.bone, kids: [], sprout: true, age: host.wood ? step : host.age + step });
    }
    if (nodes.length === first) break;
    for (let i = first; i < nodes.length; i++) enter(i);
    open = open.filter((point) => point.rounds <= patience && near(point.p, kill, false) === undefined);
  }
  type Branch = { nodes: number[]; parent: number; kids: number[]; lengthM: number; order: number };
  const depth = new Float64Array(nodes.length);
  for (let i = nodes.length - 1; i >= 0; i--) if (!nodes[i]!.wood) depth[nodes[i]!.parent] = Math.max(depth[nodes[i]!.parent]!, depth[i]! + step);
  const branches: Branch[] = [];
  const owner = new Int32Array(nodes.length).fill(-1);
  const start = (fork: number, child: number, parent: number): void => {
    const b: Branch = { nodes: [fork], parent, kids: [], lengthM: 0, order: parent < 0 ? 1 : branches[parent]!.order + 1 };
    const index = branches.push(b) - 1;
    if (parent >= 0) branches[parent]!.kids.push(index);
    for (let at = child; at >= 0; ) {
      b.nodes.push(at);
      owner[at] = index;
      const kids = [...nodes[at]!.kids].sort((x, y) => depth[y]! - depth[x]!);
      for (const side of kids.slice(1)) pending.push([at, side, index]);
      at = kids[0] ?? -1;
    }
    b.lengthM = (b.nodes.length - 1) * step;
  };
  const pending: [number, number, number][] = [];
  nodes.forEach((n, i) => { if (n.wood) for (const kid of n.kids) pending.push([i, kid, -1]); });
  for (let k = 0; k < pending.length; k++) start(...pending[k]!);
  const kept = new Set<number>();
  const ready = branches.map((b, i) => ({ b, i })).filter(({ b }) => b.parent < 0);
  while (kept.size < habit.lofts && ready.length > 0) {
    ready.sort((x, y) => x.b.lengthM - y.b.lengthM);
    const { b, i } = ready.pop()!;
    if (b.lengthM < habit.minLengthM) break;
    kept.add(i);
    for (const kid of b.kids) ready.push({ b: branches[kid]!, i: kid });
  }
  const slack = (index: number): void => {
    const b = branches[index]!;
    const at = b.nodes.map((n) => nodes[n]!.p);
    for (let pass = 0; pass < 3; pass++) for (let k = 1; k < at.length - 1; k++) at[k] = mix(at[k]!, mix(at[k - 1]!, at[k + 1]!, 0.5), 0.5);
    b.nodes.forEach((n, k) => { if (k > 0) nodes[n]!.p = at[k]!; });
    for (const kid of b.kids) slack(kid);
  };
  branches.forEach((b, i) => { if (b.parent < 0) slack(i); });
  const radius = new Float64Array(nodes.length);
  const tipR = Math.max(minR, habit.tipRadiusM);
  const thick = (index: number): void => {
    const b = branches[index]!;
    const fork = nodes[b.nodes[0]!]!;
    const leads = fork.wood && nodes[b.nodes[0]! + 1]?.wood !== true && fork.kids[0] === b.nodes[1] && [...fork.kids].sort((x, y) => depth[y]! - depth[x]!)[0] === b.nodes[1];
    const host = fork.wood ? fork.r : radius[b.nodes[0]!]!;
    const r0 = Math.max(tipR, Math.min(host * (leads ? (habit.leaderShare ?? 0.85) : (habit.lateralShare ?? 0.5)), leads ? Infinity : b.lengthM / (habit.slender ?? 45) / 2));
    b.nodes.forEach((n, k) => { if (k > 0) radius[n] = r0 + (tipR - r0) * ((k - 1) / Math.max(1, b.nodes.length - 2)) ** 0.85; });
    for (const kid of b.kids) thick(kid);
  };
  branches.forEach((b, i) => { if (b.parent < 0) thick(i); });
  const finished = new Map<number, { readonly path: Vec[]; readonly radii: number[] }>();
  const finish = (index: number, carried: Vec): void => {
    const b = branches[index]!;
    const fork = nodes[b.nodes[0]!]!;
    const fitted = b.nodes.map((n, k) => radius[k === 0 ? b.nodes[1]! : n]!);
    const lead = fork.wood ? [] : [add(add(fork.p, carried), mul(fork.d, -step * 0.5))];
    const raw = [...lead, ...b.nodes.map((n) => add(nodes[n]!.p, carried))];
    const sections = habit.sections ?? Math.max(4, Math.min(8, Math.round(b.lengthM / (step * 2)) + 2));
    const curve = smooth(raw, [...lead.map(() => fitted[0]!), ...fitted], sections + lead.length);
    const ends = fork.wood && nodes[b.nodes[0]! + 1]?.wood !== true;
    const grown = lifted(fork.wood ? curve.path : [add(fork.p, carried), ...curve.path.slice(lead.length + 1)], habit, b.lengthM);
    const path = ends ? [add(fork.p, mul(fork.d, -0.1)), ...grown] : grown;
    finished.set(index, { path, radii: ends ? [curve.values[0]!, ...curve.values] : curve.values.slice(lead.length) });
    for (const kid of b.kids) {
      if (!kept.has(kid)) continue;
      const at = b.nodes.indexOf(branches[kid]!.nodes[0]!);
      const u = (Math.max(0, at) / Math.max(1, b.nodes.length - 1)) * (grown.length - 1);
      const i = Math.min(grown.length - 2, Math.floor(u));
      finish(kid, sub(mix(grown[i]!, grown[i + 1]!, u - i), nodes[branches[kid]!.nodes[0]!]!.p));
    }
  };
  branches.forEach((b, i) => { if (b.parent < 0 && kept.has(i)) finish(i, [0, 0, 0]); });
  const twigs: Twig[] = [];
  [...kept].sort((a, b) => branches[b]!.lengthM - branches[a]!.lengthM).forEach((index) => {
    const b = branches[index]!;
    const { path, radii } = finished.get(index)!;
    twigs.push({ key: `${habit.seed}/${scale}/${twigs.length}`, bone: nodes[b.nodes[0]!]!.bone, order: b.order, path, radii, lengthM: pathLength(path) });
  });
  return twigs;
}

/** 🔱️ The terminal habit of a species on top of the grown wood: short shoots near the end of every branch of at least `minLengthM`, at `nodes` nodes `everyM` apart counted back from the tip, arranged by `phyllotaxis` (`opposite`: a pair a node, each node a quarter turned; `alternate`: one a node, turned by `divergenceDeg`, default the golden angle; `distichous`: two rows; `whorled`: `whorl` a node), standing `angleDeg` off the branch, `lengthM` long and `radiusM` thick, their outer half lifted by `lift` of their length (negative hangs). `keep` is the share of nodes that carry shoots. The ends are few and stout for ash and horse chestnut, many and thin for birch and lime. */
export function ends(plant: Plant, scale: Scale, twigs: readonly Twig[], spec: { readonly seed: string; readonly phyllotaxis: "opposite" | "alternate" | "distichous" | "whorled"; readonly whorl?: number; readonly divergenceDeg?: number; readonly nodes: number; readonly everyM: number; readonly angleDeg: number; readonly lengthM: number; readonly radiusM: number; readonly lift: number; readonly minLengthM?: number; readonly keep?: number; readonly orders?: readonly number[] }): Twig[] {
  const minR = featureOf(scale) / 2;
  const out: Twig[] = [];
  for (const t of twigs) {
    if (t.lengthM < (spec.minLengthM ?? spec.everyM * (spec.nodes + 0.5)) || (spec.orders !== undefined && !spec.orders.includes(t.order))) continue;
    const phase = rnd(`${spec.seed}/${t.key}/phase`) * 2 * Math.PI;
    for (let j = 0; j < spec.nodes; j++) {
      if (rnd(`${spec.seed}/${t.key}/${j}/keep`) >= (spec.keep ?? 1)) continue;
      const node = along(t.path, t.radii, t.lengthM - spec.everyM * (j + 0.6 + 0.3 * rnd(`${spec.seed}/${t.key}/${j}/at`)));
      const e1 = square(node.d, UP);
      const e2 = cross(node.d, e1);
      const turns = spec.phyllotaxis === "opposite" ? [phase + (j * Math.PI) / 2, phase + (j * Math.PI) / 2 + Math.PI] : spec.phyllotaxis === "distichous" ? [Math.PI / 2 + j * Math.PI] : spec.phyllotaxis === "whorled" ? Array.from({ length: spec.whorl ?? 3 }, (_, k) => phase + j + (k * 2 * Math.PI) / (spec.whorl ?? 3)) : [phase + j * rad(spec.divergenceDeg ?? 137.5)];
      turns.forEach((azimuth, k) => {
        const key = `${t.key}/e${j}.${k}`;
        const angle = rad(spec.angleDeg + 8 * sway(`${spec.seed}/${key}/angle`));
        const d = unit(add(mul(node.d, Math.cos(angle)), mul(add(mul(e1, Math.cos(azimuth)), mul(e2, Math.sin(azimuth))), Math.sin(angle))));
        const lengthM = spec.lengthM * (0.75 + 0.5 * rnd(`${spec.seed}/${key}/length`)) * (1 - 0.15 * j);
        const r0 = Math.max(minR, Math.min(node.r, spec.radiusM));
        const straight = [0, 1, 2, 3].map((i) => add(node.p, mul(d, (lengthM * i) / 3)));
        const path = straight.map((p, i) => add(p, mul(UP, spec.lift * lengthM * (i / 3) ** 2)));
        out.push({ key, bone: t.bone, order: t.order + 1, path, radii: tapered(r0, Math.max(minR, r0 * 0.8), 3), lengthM: pathLength(path) });
      });
    }
  }
  return out;
}

/** 🪵️ Twigs as solids, numbered in the order given. The two twigs of an opposite pair (keys ending `.0` and `.1` at one node) are one loft from tip through the node to tip, which halves the solids of an opposite species; `paired: false` keeps one solid a twig. */
export function twigSolids(plant: Plant, twigs: readonly Twig[], dress: Dress, paired = true): VolumeSolid[] {
  const partner = new Map(twigs.map((t) => [t.key, t]));
  const solids: VolumeSolid[] = [];
  for (const t of twigs) {
    const other = paired && /\.[01]$/u.test(t.key) ? partner.get(t.key.slice(0, -1) + (t.key.endsWith("0") ? "1" : "0")) : undefined;
    if (other !== undefined && other.bone === t.bone && len(sub(other.path[0]!, t.path[0]!)) < 1e-9) {
      if (t.key.endsWith("0")) solids.push(axisSolid(plant, t.bone, [...t.path.slice().reverse(), ...other.path.slice(1)], [...t.radii.slice().reverse(), ...other.radii.slice(1)], dress, solids.length + 1));
    } else solids.push(axisSolid(plant, t.bone, t.path, t.radii, dress, solids.length + 1));
  }
  return solids;
}
//#endregion

//#region 📍️ Places
/** 📍️ A place that carries an organ: the point on the centre line of its twig, the twig direction there (`axis`), the direction the organ points (`out`), the twig radius, the bone, and how exposed it is (0 inside, 1 outer top). */
export type Site = { readonly key: string; readonly p: Vec; readonly axis: Vec; readonly out: Vec; readonly r: number; readonly bone: Slug; readonly order: number; readonly exposure: number };

/** 🔚️ The ends of twigs: where terminal buds, end clusters and leaf tufts sit. `orders` restricts them. */
export const tips = (plant: Plant, twigs: readonly Twig[], orders?: readonly number[]): Site[] => twigs.filter((t) => orders === undefined || orders.includes(t.order)).map((t) => {
  const end = along(t.path, t.radii, t.lengthM * 2);
  return { key: `${t.key}/tip`, p: end.p, axis: end.d, out: end.d, r: end.r, bone: t.bone, order: t.order, exposure: exposure(plant, end.p) };
});

/** 🧷️ Places along twigs: lateral buds, spurs, flower clusters on last year's wood, hanging fruit. One every `everyM` from the share `from` to the share `to` of the length (or only the outer `lastM` metres), arranged by `phyllotaxis`, pointing `angleDeg` off the twig. */
export function nodes(plant: Plant, twigs: readonly Twig[], spec: { readonly everyM: number; readonly phyllotaxis: "opposite" | "alternate" | "distichous" | "whorled"; readonly angleDeg: number; readonly from?: number; readonly to?: number; readonly lastM?: number; readonly orders?: readonly number[]; readonly divergenceDeg?: number; readonly whorl?: number }): Site[] {
  const sites: Site[] = [];
  for (const t of twigs) {
    if (spec.orders !== undefined && !spec.orders.includes(t.order)) continue;
    const length = pathLength(t.path);
    const [lo, hi] = [Math.max((spec.from ?? 0.1) * length, spec.lastM === undefined ? 0 : length - spec.lastM), (spec.to ?? 0.97) * length];
    const phase = rnd(`${t.key}/node-phase`) * 6.283;
    for (let j = 0, s = lo + spec.everyM * 0.5 * rnd(`${t.key}/node-first`); s < hi; j++, s += spec.everyM) {
      const at = along(t.path, t.radii, s);
      const e1 = square(at.d, UP);
      const e2 = cross(at.d, e1);
      const turns = spec.phyllotaxis === "opposite" ? [phase + (j * Math.PI) / 2, phase + (j * Math.PI) / 2 + Math.PI] : spec.phyllotaxis === "distichous" ? [Math.PI / 2 + j * Math.PI] : spec.phyllotaxis === "whorled" ? Array.from({ length: spec.whorl ?? 3 }, (_, k) => phase + j + (k * 2 * Math.PI) / (spec.whorl ?? 3)) : [phase + j * rad(spec.divergenceDeg ?? 137.5)];
      turns.forEach((azimuth, k) => sites.push({ key: `${t.key}/n${j}.${k}`, p: at.p, axis: at.d, out: unit(add(mul(at.d, Math.cos(rad(spec.angleDeg))), mul(add(mul(e1, Math.cos(azimuth)), mul(e2, Math.sin(azimuth))), Math.sin(rad(spec.angleDeg))))), r: at.r, bone: t.bone, order: t.order, exposure: exposure(plant, at.p) }));
    }
  }
  return sites;
}

/** ✂️ At most `count` places (a share when `count` ≤ 1): the most exposed first with `by: "exposure"`, an even hashed spread with `by: "chance"`; `least` and `most` bound the exposure. */
export function take(sites: readonly Site[], count: number, by: "exposure" | "chance" = "chance", bounds: { readonly least?: number; readonly most?: number; readonly seed?: string } = {}): Site[] {
  const pool = sites.filter((s) => s.exposure >= (bounds.least ?? 0) && s.exposure <= (bounds.most ?? 1));
  const n = count <= 1 ? Math.round(pool.length * count) : Math.min(pool.length, count);
  const score = (s: Site): number => (by === "exposure" ? -s.exposure : rnd(`${bounds.seed ?? ""}/${s.key}/take`));
  return [...pool].sort((a, b) => score(a) - score(b)).slice(0, n);
}

const footOf = (site: Site): Vec => {
  const side = sub(site.out, mul(site.axis, dot(site.out, site.axis)));
  return len(side) < 1e-3 ? site.p : add(site.p, mul(unit(side), site.r * 0.7));
};
const hung = (site: Site, hang: number, key: string, splay = 0.12): Vec => unit(add(add(mul(site.out, 1 - hang), mul(DOWN, hang)), [sway(`${key}/hx`) * splay, 0, sway(`${key}/hz`) * splay]));
//#endregion

//#region 🌸️ Organs
/** 🌰️ Buds: one ellipsoid of `lengthM` by `widthM` per place, its base sunk in the twig, pressed to it by `pressed` (0 standing off as the place points, 1 along the twig). `across` lays a pair of opposite buds as one ellipsoid through the twig. Dimensions under the feature of the scale are raised to it up to `enlarge` times (default 1.6), else the bud is left out. */
export function buds(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly widthM: number; readonly pressed?: number; readonly across?: boolean; readonly enlarge?: number }): VolumeSolid[] {
  if (featureOf(scale) / spec.widthM > (spec.enlarge ?? 1.6)) return [];
  const k = Math.max(1, (featureOf(scale) * 1.08) / spec.widthM);
  return sites.map((site, i) => {
    if (spec.across) return blob(plant, site.bone, site.p, square(site.axis, site.out), site.axis, [site.r + spec.lengthM * k * 0.8, (spec.widthM * k) / 2, (spec.widthM * k) / 2], spec, i + 1);
    const d = unit(mix(site.out, site.axis, spec.pressed ?? 0));
    return blob(plant, site.bone, add(footOf(site), mul(d, spec.lengthM * k * 0.3)), d, site.axis, [(spec.lengthM * k) / 2, (spec.widthM * k) / 2, (spec.widthM * k) / 2], spec, i + 1);
  });
}

/** 🐛️ Catkins: `count` capsules of `lengthM` by `widthM` per place, hanging by `hang` (1 plumb, 0 as the place points) and fanned by `fanDeg` about the plumb line; one solid per place. */
export function catkins(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly widthM: number; readonly count: number; readonly hang: number; readonly fanDeg?: number }): VolumeSolid[] {
  const r = Math.max(spec.widthM, featureOf(scale)) / 2;
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const foot = footOf(site);
    const plumb = hung(site, spec.hang, site.key, 0.05);
    const d = turn(plumb, square(plumb, site.axis), rad(spec.count > 1 ? (spec.fanDeg ?? 14) : 0));
    const length = spec.lengthM * (0.8 + 0.4 * rnd(`${site.key}/catkin`));
    return { ...base(spec, site.bone, i + 1), ...(length >= 40 * r ? { slender: true } : {}), kind: "capsule" as const, p0: v4(local(frame, foot)), p1: v4(local(frame, add(foot, mul(d, length)))), r0: q4(r), r1: q4(r * 0.8), ...(spec.count > 1 ? { repeat: stepped(frame, spec.count, foot, plumb, (2 * Math.PI) / spec.count) } : {}) };
  });
}

/** 🌼️ How a species flowers. `flowerM` is the width of one flower (or floret blob), `petals` their number, `count` the flowers or blobs of a cluster, `lengthM` and `widthM` the cluster, `hang` 0 standing as the place points to 1 plumb.
 * `single`: one flower, its petals one repeated sheet (1:50). `double`: a filled flower, the petals on a golden spiral (1:50). `cluster`: `count` flowers on stalks of `lengthM` (each `single` or, with `double`, filled; one solid a flower). `panicle`: `tiers` rings of blobs narrowing along `lengthM`, a blob at the end (lilac, horse chestnut; one tier and no length: the tuft of ash or maple). `umbel`: a dome of blobs, two rings (rowan, elder, hawthorn). `raceme`: blobs on a spiral along `lengthM` (laburnum, black locust, wisteria). `mass`: one ellipsoid, the cluster as a whole (1:100 and coarser). */
export type Flowering = Dress & { readonly form: "single" | "double" | "cluster" | "panicle" | "umbel" | "raceme" | "mass"; readonly flowerM: number; readonly petals?: number; readonly count?: number; readonly lengthM?: number; readonly widthM?: number; readonly hang: number; readonly double?: boolean; readonly tiers?: number; readonly cupDeg?: number };

function flower(plant: Plant, scale: Scale, bone: Slug, centre: Vec, d: Vec, spec: Flowering, filled: boolean, key: string, n: number): VolumeSolid {
  const frame = plant.frames[bone]!;
  const size = Math.max(spec.flowerM, featureOf(scale) * 2);
  const petals = spec.petals ?? 5;
  const side = turn(square(d, UP), d, rnd(`${key}/spin`) * 6.283);
  const cup = rad(spec.cupDeg ?? (filled ? 35 : 20));
  const lay = unit(add(mul(side, Math.cos(cup)), mul(d, Math.sin(cup))));
  const reachM = filled ? size * 0.3 : size * 0.27;
  const petal = blob(plant, bone, add(centre, mul(lay, reachM)), lay, d, [filled ? size * 0.24 : size * 0.25, size * (filled ? 0.2 : Math.min(0.24, 1.5 / petals)), Math.max(size * 0.02, 0.0004)], spec, n);
  return { ...petal, repeat: filled ? stepped(frame, Math.min(petals, 34), centre, d, GOLDEN, (size * 0.35) / Math.min(petals, 34)) : stepped(frame, petals, centre, d, (2 * Math.PI) / petals) };
}

/** 🌸️ Blossom at places, by {@link Flowering}. Ordered place by place, so a share of the part keeps whole clusters only when every cluster is one solid. */
export function blossom(plant: Plant, scale: Scale, sites: readonly Site[], spec: Flowering): VolumeSolid[] {
  const solids: VolumeSolid[] = [];
  const feature = featureOf(scale);
  const next = (): number => solids.length + 1;
  for (const site of sites) {
    const frame = plant.frames[site.bone]!;
    const foot = footOf(site);
    const d = hung(site, spec.hang, site.key);
    const side = turn(square(d, UP), d, rnd(`${site.key}/side`) * 6.283);
    const [length, width, count] = [spec.lengthM ?? spec.flowerM, spec.widthM ?? spec.flowerM, spec.count ?? 1];
    const floret = Math.max(spec.flowerM, feature) / 2;
    if (spec.form === "single" || spec.form === "double") solids.push(flower(plant, scale, site.bone, add(foot, mul(d, spec.flowerM * 0.2)), d, spec, spec.form === "double", site.key, next()));
    else if (spec.form === "cluster") for (let k = 0; k < count; k++) {
      const stalk = turn(turn(d, side, rad(count === 1 ? 0 : 22 + 14 * rnd(`${site.key}/${k}/open`))), d, (k * 2 * Math.PI) / count + sway(`${site.key}/${k}/turn`) * 0.5);
      solids.push(flower(plant, scale, site.bone, add(foot, mul(stalk, length * (0.75 + 0.5 * rnd(`${site.key}/${k}/stalk`)))), unit(mix(stalk, DOWN, spec.hang * 0.5)), spec, spec.double === true, `${site.key}/${k}`, next()));
    }
    else if (spec.form === "panicle") {
      const tiers = spec.tiers ?? 3;
      for (let k = 0; k < tiers; k++) {
        const t = tiers === 1 ? 0.5 : k / tiers;
        const ring = tiers === 1 ? floret * 0.9 : Math.max(floret * 0.9, (width / 2 - floret) * (1 - 0.75 * t));
        const each = Math.max(3, Math.min(count, Math.round((2 * Math.PI * ring) / (floret * 1.5))));
        solids.push({ ...blob(plant, site.bone, add(add(foot, mul(d, floret * 0.5 + length * t * 0.85)), mul(side, ring)), d, side, [floret, floret, floret], spec, next()), repeat: stepped(frame, each, foot, d, (2 * Math.PI) / each + 0.31, tiers === 1 ? 0 : (length * 0.5) / tiers / each) });
      }
      if (tiers > 1 || length > floret * 3) solids.push(blob(plant, site.bone, add(foot, mul(d, Math.max(length - floret, floret))), d, side, [floret * 1.1, floret, floret], spec, next()));
    }
    else if (spec.form === "umbel") for (const [tilt, each] of [[62, count], [25, Math.max(3, Math.round(count / 2))]] as const) {
      const ray = turn(d, side, rad(tilt));
      solids.push({ ...blob(plant, site.bone, add(foot, mul(ray, Math.max(length, width / 2))), ray, d, [floret, floret, floret * 0.8], spec, next()), repeat: stepped(frame, each, foot, d, (2 * Math.PI) / each) });
    }
    else if (spec.form === "raceme") solids.push({ ...blob(plant, site.bone, add(add(foot, mul(d, floret)), mul(side, Math.max(width / 2 - floret, floret * 0.5))), d, side, [floret, floret, floret], spec, next()), repeat: stepped(frame, count, foot, d, GOLDEN, (length - 2 * floret) / Math.max(1, count - 1)) });
    else solids.push(blob(plant, site.bone, add(foot, mul(d, Math.max(length, feature) * 0.42)), d, side, [Math.max(length, feature) / 2, Math.max(width, feature) / 2, Math.max(width, feature) / 2], spec, next()));
  }
  return solids;
}

/** 🍎️ How a species fruits. `sizeM` is the fruit (blade length for wings, cone length), `widthM` its width, `count` fruits per place, `stalkM` the stalk (kept only when `stalk` dresses it as a solid: a fruit never hangs free of its twig), `hang` 0 standing to 1 plumb, `spreadDeg` how far the fruits of a bunch stand apart.
 * `drupe`, `pome`, `berry`: round fruit on a stalk, `count` about the stalk end (cherry pairs, apple). `nut`: nut and husk, two solids (beech mast, chestnut, walnut, acorn in its cup). `samara`: `count` winged nutlets about the stalk (2 for maple, 1 for elm). `keys`: a hanging bunch of `count` blades on a spiral (ash, hornbeam, lime with its bract, tree of heaven). `cone`: one body of revolution with `ridges` scale rows, standing (fir, cedar) or hanging (spruce, alder, larch). `pod`: `count` flat pods hanging (locust, laburnum, wisteria, catalpa). `capsule`: `count` dry capsules standing as a ring (lilac, rhododendron). `berries`: a rounded bunch, `count` berries on two rings and an end berry (rowan, elder, ivy, grape with `tiers`). `head`: a disc with `count` ray florets (sunflower; no rays when `count` is 0). `mass`: one ellipsoid for the whole bunch (coarser scales). */
export type Fruiting = Dress & { readonly form: "drupe" | "pome" | "berry" | "nut" | "samara" | "keys" | "cone" | "pod" | "capsule" | "berries" | "head" | "mass"; readonly sizeM: number; readonly widthM?: number; readonly count?: number; readonly stalkM?: number; readonly hang: number; readonly spreadDeg?: number; readonly ridges?: number; readonly tiers?: number; readonly husk?: Dress; readonly stalk?: Dress };

/** 🍒️ Fruit at places, by {@link Fruiting}; solids of the husk and the stalk carry their own dress and numbering. */
export function fruit(plant: Plant, scale: Scale, sites: readonly Site[], spec: Fruiting): VolumeSolid[] {
  const solids: VolumeSolid[] = [];
  const feature = featureOf(scale);
  let [main, husks, stalks] = [0, 0, 0];
  const next = (): number => ++main;
  for (const site of sites) {
    const frame = plant.frames[site.bone]!;
    const foot = footOf(site);
    const d = hung(site, spec.hang, site.key);
    const side = turn(square(d, UP), d, rnd(`${site.key}/side`) * 6.283);
    const [size, width, count, stalk] = [Math.max(spec.sizeM, feature), Math.max(spec.widthM ?? spec.sizeM, spec.form === "keys" || spec.form === "samara" ? 0 : feature), spec.count ?? 1, spec.stalk === undefined ? 0 : (spec.stalkM ?? 0)];
    const spread = rad(spec.spreadDeg ?? 18);
    const ring = (solid: VolumeSolid, each: number, angle = (2 * Math.PI) / each, pitch = 0): VolumeSolid => (each > 1 ? { ...solid, repeat: stepped(frame, each, foot, d, angle, pitch) } : solid);
    if (spec.stalk !== undefined && stalk > 0) { solids.push({ ...base(spec.stalk, site.bone, ++stalks), slender: true, kind: "capsule", p0: v4(local(frame, foot)), p1: v4(local(frame, add(foot, mul(d, stalk)))), r0: q4(feature / 2), r1: q4(feature / 2) }); }
    switch (spec.form) {
      case "drupe": case "pome": case "berry": {
        const lean = turn(d, side, count > 1 ? spread : 0);
        solids.push(ring(blob(plant, site.bone, add(foot, mul(lean, stalk + size / 2)), lean, side, [(size / 2) * (spec.form === "pome" ? 0.9 : 1), width / 2, width / 2], spec, next()), count));
        break;
      }
      case "nut": {
        const centre = add(foot, mul(d, stalk + size / 2));
        solids.push(blob(plant, site.bone, centre, d, side, [size / 2, width / 2, width / 2], spec, next()));
        if (spec.husk !== undefined) solids.push(blob(plant, site.bone, add(centre, mul(d, -size * 0.22)), d, side, [size * 0.4, width * 0.58, width * 0.58], spec.husk, ++husks));
        break;
      }
      case "samara": {
        const lean = turn(d, side, count > 1 ? Math.PI / 2 - spread : 0);
        solids.push(ring(blob(plant, site.bone, add(foot, add(mul(d, stalk), mul(lean, size / 2))), lean, d, [size / 2, width / 2, Math.max(width / 40, 0.0003)], spec, next()), count));
        break;
      }
      case "keys": case "pod": {
        const lean = turn(d, side, spread);
        const blade = blob(plant, site.bone, add(foot, mul(lean, stalk + size / 2)), lean, side, [size / 2, width / 2, spec.form === "pod" ? Math.max(width / 8, feature / 2) : Math.max(width / 40, 0.0003)], spec, next());
        solids.push(count > 1 ? { ...blade, repeat: stepped(frame, count, foot, d, GOLDEN, spec.form === "keys" ? (size * 0.5) / count : 0) } : blade);
        break;
      }
      case "cone": {
        const ridges = spec.ridges ?? 0;
        const steps = ridges === 0 ? 6 : ridges * 2;
        const profile = Array.from({ length: steps + 1 }, (_, i) => {
          const t = i / steps;
          const r = (width / 2) * Math.sin(Math.PI * (0.08 + 0.87 * t)) ** 0.8 * (ridges > 0 && i % 2 === 1 ? 1.12 : 1);
          return [q4(stalk + size * t), q4(i === 0 || i === steps ? 0 : Math.max(r, feature / 4))] as unknown as Vector2;
        });
        solids.push({ ...base(spec, site.bone, next()), kind: "revolve", profile, axis: v4(localDir(frame, d)), origin: v4(local(frame, foot)) });
        break;
      }
      case "capsule": {
        const lean = turn(d, side, count > 1 ? spread : 0);
        solids.push(ring(blob(plant, site.bone, add(foot, mul(lean, stalk + size / 2)), lean, side, [size / 2, width / 2, width / 2], spec, next()), count));
        break;
      }
      case "berries": {
        const tiers = spec.tiers ?? 2;
        for (let k = 0; k < tiers; k++) {
          const t = k / tiers;
          const each = Math.max(3, Math.round((count / tiers) * (1 - 0.4 * t)));
          const lean = turn(d, side, spread * (2.4 - 1.6 * t));
          solids.push(ring(blob(plant, site.bone, add(foot, mul(lean, stalk * (0.7 + 0.5 * t) + size / 2)), lean, side, [size / 2, size / 2, size / 2], spec, next()), each, (2 * Math.PI) / each + 0.4));
        }
        solids.push(blob(plant, site.bone, add(foot, mul(d, stalk * 1.25 + size / 2)), d, side, [size / 2, size / 2, size / 2], spec, next()));
        break;
      }
      case "head": {
        const centre = add(foot, mul(d, stalk));
        solids.push(blob(plant, site.bone, centre, d, side, [Math.max(width * 0.12, feature / 2), width / 2, width / 2], spec, next()));
        if (count > 0 && spec.husk !== undefined) solids.push({ ...blob(plant, site.bone, add(centre, mul(side, width / 2 + size * 0.4)), side, d, [size / 2, Math.min(size / 4, (Math.PI * width) / count), Math.max(size / 40, 0.0003)], spec.husk, ++husks), repeat: stepped(frame, count, centre, d, (2 * Math.PI) / count) });
        break;
      }
      case "mass": solids.push(blob(plant, site.bone, add(foot, mul(d, stalk + size / 2)), d, side, [size / 2, width / 2, width / 2], spec, next()));
    }
  }
  return solids;
}

/** 🍃️ The outline of a leaf blade in its own plane, stalk at the origin, tip at [`lengthM`, 0], metres. `simple`: ovate, pointed (`pointed` 0 round to 1 drawn out). `lobed`: `lobes` rounded lobes a side, cut in by `depth` (oak). `pinnate`: `leaflets` (odd) on a rachis (ash, rowan, locust, walnut). `palmate`: `lobes` points from the stalk end, cut in by `depth` (0.45 maple, 0.6 plane, 0.9 the leaflets of horse chestnut). */
export function outline(spec: { readonly kind: "simple" | "lobed" | "pinnate" | "palmate"; readonly lengthM: number; readonly widthM: number; readonly stalk?: number; readonly lobes?: number; readonly depth?: number; readonly leaflets?: number; readonly pointed?: number }): Vector2[] {
  const [l, w] = [spec.lengthM, spec.widthM / 2];
  const x0 = (spec.stalk ?? (spec.kind === "palmate" ? 0.3 : 0.12)) * l;
  const h = Math.max(l * 0.012, 0.0006);
  const mirror = (upper: Vector2[]): Vector2[] => [...upper, ...upper.slice().reverse().map(([x, y]) => [x, -y] as unknown as Vector2)].map(([x, y]) => [q4(x), q4(y)] as unknown as Vector2);
  if (spec.kind === "pinnate") {
    const pairs = Math.max(1, Math.floor(((spec.leaflets ?? 9) - 1) / 2));
    const gap = (l * 0.78 - x0) / pairs;
    const upper: Vector2[] = [[0, h]];
    for (let i = 0; i < pairs; i++) {
      const x = x0 + gap * i;
      const reach = w * (0.75 + 0.25 * Math.sin((Math.PI * (i + 0.6)) / pairs));
      upper.push([x, h], [x + gap * 0.12, reach * 0.55], [x + gap * 0.62, reach], [x + gap * 0.66, reach * 0.4], [x + gap * 0.5, h]);
    }
    upper.push([l * 0.78, h], [l * 0.84, w * 0.42], [l, 0.0002]);
    return mirror(upper);
  }
  if (spec.kind === "palmate") {
    const lobes = spec.lobes ?? 5;
    const depth = spec.depth ?? 0.45;
    const fan = rad(lobes >= 7 ? 135 : 115);
    const upper: Vector2[] = [[0, h], [x0 - h, h]];
    const half = (lobes - 1) / 2;
    for (let k = half; k >= 0; k--) {
      const a = (fan * k) / Math.max(half, 1);
      const r = (l - x0) * (1 - 0.32 * (k / Math.max(half, 1)) ** 1.3) * (a > Math.PI / 2 ? 0.8 : 1);
      const span = fan / Math.max(half, 1) / 2;
      const bound = (angle: number, radius: number): Vector2 => [x0 + radius * Math.cos(angle), Math.min(Math.max(radius * Math.sin(angle), k === 0 ? 0.0002 : h), w)] as unknown as Vector2;
      if (k < half) upper.push(bound(a + span, (l - x0) * (1 - depth) * 0.75));
      upper.push(bound(a + span * 0.35, r * 0.72));
      if (k > 0) upper.push(bound(a, r), bound(a - span * 0.35, r * 0.72));
      else upper.push([l, 0.0002]);
    }
    return mirror(upper);
  }
  const steps = spec.kind === "lobed" ? (spec.lobes ?? 4) * 4 : 7;
  const pointed = spec.pointed ?? 0.5;
  const upper: Vector2[] = [[0, h], [x0, h]];
  for (let i = 1; i < steps; i++) {
    const t = i / steps;
    const belly = Math.sin(Math.PI * t ** (0.75 - 0.2 * pointed)) ** (0.8 + 0.9 * pointed * t);
    const cut = spec.kind === "lobed" ? 1 - (spec.depth ?? 0.4) * (0.5 + 0.5 * Math.cos(2 * Math.PI * (spec.lobes ?? 4) * t)) : 1;
    upper.push([x0 + (l - x0) * t, Math.max(h, w * belly * cut)]);
  }
  upper.push([l, 0.0002]);
  return mirror(upper);
}

/** 🌿️ Leaves at places: `count` blades of an {@link outline} about the twig, standing `spreadDeg` off it and turned by `stepDeg` from one to the next (default evenly; 90 with `count` 4 gives two opposite pairs), each a thin sheet; one solid per place. `needles` instead gives a tuft of `count` needles of `lengthM` by `widthM` on a spiral. `droop` hangs the blades (0 as set, 1 plumb). */
export function leaves(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly blade?: readonly Vector2[]; readonly needles?: { readonly lengthM: number; readonly widthM: number }; readonly count: number; readonly spreadDeg: number; readonly stepDeg?: number; readonly thicknessM?: number; readonly droop?: number; readonly size?: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const foot = footOf(site);
    const axis = unit(mix(site.axis, DOWN, spec.droop ?? 0));
    const side = turn(square(axis, UP), axis, rnd(`${site.key}/leaf`) * 6.283);
    const lay = turn(axis, cross(axis, side), -rad(spec.spreadDeg + 10 * sway(`${site.key}/spread`)));
    const repeat = stepped(frame, spec.count, foot, axis, spec.stepDeg === undefined ? (2 * Math.PI) / spec.count : rad(spec.stepDeg), spec.needles ? (spec.needles.lengthM * 0.6) / spec.count : 0);
    if (spec.needles !== undefined) { const r = Math.max(spec.needles.widthM, feature) / 2; return { ...base(spec, site.bone, i + 1), ...(spec.needles.lengthM >= 40 * r ? { slender: true } : {}), kind: "capsule" as const, p0: v4(local(frame, foot)), p1: v4(local(frame, add(foot, mul(lay, spec.needles.lengthM)))), r0: q4(r), r1: q4(r), repeat }; }
    const thick = spec.thicknessM ?? 0.0006;
    const size = (spec.size ?? 1) * (0.85 + 0.3 * rnd(`${site.key}/size`));
    return { ...base(spec, site.bone, i + 1), sheet: true, kind: "extrude" as const, profile: spec.blade!, plane: "xy" as const, from: q4(-thick / 2), to: q4(thick / 2), transform: { translation: v4(local(frame, foot)), rotation: facing(frame, lay, cross(axis, side)), ...(Math.abs(size - 1) < 1e-3 ? {} : { scale: [q4(size), q4(size), 1] as [number, number, number] }) }, repeat };
  });
}
//#endregion

//#region 🍂️ Ground and weather
/** 🍂️ Fallen leaves on the ground about `centre` (default the foot of the crown axis) out to `radiusM`: three times `rings` groups of a few flat leaves of `leafM` of the role `ground`, each one repeated sheet on a short flat arc about a centre of its own, scattered over the disc so that no rings or circles show; `carpet` instead lays one thin disc of `thicknessM` (coarser scales). The bone is the root of the rig. */
export function litter(plant: Plant, scale: Scale, spec: Dress & { readonly radiusM: number; readonly rings: number; readonly leafM: number; readonly widthM?: number; readonly centre?: Vec; readonly carpet?: boolean; readonly thicknessM?: number; readonly density?: number }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  const frame = plant.frames[bone]!;
  const centre: Vec = spec.centre ?? [plant.crown.centre[0], 0, plant.crown.centre[2]];
  const thick = spec.thicknessM ?? 0.002;
  const dress = { ...spec, role: spec.role ?? ("ground" as const) };
  if (spec.carpet) return Array.from({ length: spec.rings }, (_, i) => {
    const r = spec.radiusM * (spec.rings === 1 ? 1 : 0.35 + 0.3 * rnd(`${spec.prefix}/carpet/${i}`));
    const at: Vec = spec.rings === 1 ? centre : add(centre, [Math.cos(i * GOLDEN) * spec.radiusM * 0.55, 0, Math.sin(i * GOLDEN) * spec.radiusM * 0.55]);
    return blob(plant, bone, add(at, [0, thick / 2, 0]), [1, 0, 0], [0, 0, 1], [r, r * (0.7 + 0.3 * rnd(`${spec.prefix}/carpet/${i}/w`)), thick / 2], dress, i + 1);
  });
  const leaf = Math.max(spec.leafM, featureOf(scale) * 1.2);
  const groups = spec.rings * 3;
  return Array.from({ length: groups }, (_, i) => {
    const key = `${spec.prefix}/group/${i}`;
    const [off, about] = [spec.radiusM * Math.sqrt((i + rnd(`${key}/d`)) / groups), i * GOLDEN + sway(`${key}/a`)];
    const start = add(centre, [off * Math.cos(about), thick / 2, off * Math.sin(about)]);
    const r = spec.radiusM * (0.15 + 0.5 * rnd(`${key}/r`));
    const turn = rnd(`${key}/turn`) * 6.283;
    const origin = add(start, [-r * Math.cos(turn), -thick / 2, -r * Math.sin(turn)]);
    const count = Math.max(2, Math.min(8, Math.round(5 * (spec.density ?? 1) + 3 * rnd(`${key}/n`))));
    const yaw = rnd(`${key}/yaw`) * 6.283;
    const lay: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    return { ...blob(plant, bone, start, lay, cross(lay, UP), [leaf / 2, (spec.widthM ?? leaf * 0.5) / 2, thick / 2], dress, i + 1), repeat: stepped(frame, count, origin, UP, ((leaf * (1.6 + 2.4 * rnd(`${key}/gap`))) / r) * (sway(`${key}/way`) < 0 ? -1 : 1)) };
  });
}

/** ❄️ Snow lying on the upper side: on every axis (wood of the asset or grown twigs) at least `minRadiusM` thick, a flat ridge of `depthM` along the stretches that rise less than `maxSlopeDeg`; on every crown mass given, a cap `depthM` proud of its top that hides inside it elsewhere. */
export function snow(plant: Plant, scale: Scale, spec: Dress & { readonly on: readonly (Wood | Twig)[]; readonly masses?: readonly Mass[]; readonly depthM: number; readonly maxSlopeDeg?: number; readonly minRadiusM?: number; readonly coverage?: number }): VolumeSolid[] {
  const solids: VolumeSolid[] = [];
  const feature = featureOf(scale);
  const depth = Math.max(spec.depthM, feature);
  const steep = Math.sin(rad(spec.maxSlopeDeg ?? 50));
  for (const axis of spec.on) {
    const frame = plant.frames[axis.bone]!;
    let run: number[] = [];
    const flush = (): void => {
      if (run.length >= 2) solids.push({ ...base(spec, axis.bone, solids.length + 1), kind: "loft", sections: run.map((i, k) => {
        const d = unit(sub(axis.path[Math.min(i + 1, axis.path.length - 1)]!, axis.path[Math.max(i - 1, 0)]!));
        const top = square(d, UP);
        const fade = k === 0 || k === run.length - 1 ? 0.6 : 1;
        const [rx, ry] = [Math.max(axis.radii[i]! * 0.9, feature / 2) * fade, (depth / 2) * Math.min(1, 0.5 + axis.radii[i]! / depth) * fade];
        return { at: v4(local(frame, add(axis.path[i]!, mul(top, axis.radii[i]! * 0.8 + ry * 0.7)))), rx: q4(rx), ry: q4(Math.max(ry, feature / 2)), rotation: facing(frame, cross(top, d), top) };
      }), capStart: true, capEnd: true });
      run = [];
    };
    for (let i = 0; i < axis.path.length; i++) {
      const d = unit(sub(axis.path[Math.min(i + 1, axis.path.length - 1)]!, axis.path[Math.max(i - 1, 0)]!));
      if (Math.abs(d[1]) <= steep && axis.radii[i]! >= (spec.minRadiusM ?? feature / 2)) run.push(i);
      else flush();
    }
    flush();
  }
  for (const m of spec.masses ?? []) {
    const s = spec.coverage ?? 0.86;
    solids.push({ ...base(spec, m.bone, solids.length + 1), kind: "ellipsoid", radii: v4(mul(m.radii, s)), transform: { translation: v4(local(plant.frames[m.bone]!, add(m.centre, mul(UP, depth + (1 - s) * extentAlong(m, UP))))), rotation: facing(plant.frames[m.bone]!, m.axes[0], m.axes[1]) } });
  }
  return solids;
}
//#endregion

//#region 🌾️ Herbs, grasses and vines
/** 🌾️ A clump about `centre` (world, on the ground or on a crown) of the radius `radiusM` on the bone `bone`. */
export type Clump = Dress & { readonly bone: Slug; readonly centre: Vec; readonly radiusM: number; readonly count: number; readonly heightM: number; readonly thicknessM: number };

const clumpFoot = (c: Clump, i: number): Vec => add(c.centre, [Math.cos(i * GOLDEN) * c.radiusM * Math.sqrt((i + 0.5) / c.count), 0, Math.sin(i * GOLDEN) * c.radiusM * Math.sqrt((i + 0.5) / c.count)]);

/** 🌾️ Dead culms: `count` stalks leaning out by up to `leanDeg`; the share `broken` is snapped at a random height and hangs over. One solid a culm, so that a share thins the clump evenly. */
export function culms(plant: Plant, scale: Scale, spec: Clump & { readonly leanDeg: number; readonly broken: number }): VolumeSolid[] {
  const r = Math.max(spec.thicknessM, featureOf(scale)) / 2;
  return Array.from({ length: spec.count }, (_, i) => {
    const key = `${spec.prefix}/culm/${i}`;
    const foot = clumpFoot(spec, i);
    const out = unit([foot[0] - spec.centre[0] + sway(`${key}/x`) * 0.02, 0, foot[2] - spec.centre[2] + sway(`${key}/z`) * 0.02]);
    const d = unit(add(UP, mul(out, Math.tan(rad(spec.leanDeg * (0.3 + 0.7 * rnd(`${key}/lean`)) * Math.sqrt((i + 0.5) / spec.count))))));
    const height = spec.heightM * (0.7 + 0.3 * rnd(`${key}/h`));
    if (rnd(`${key}/break`) >= spec.broken) return axisSolid(plant, spec.bone, [foot, add(foot, mul(d, height))], [r, r * 0.8], spec, i + 1);
    const knee = add(foot, mul(d, height * (0.3 + 0.4 * rnd(`${key}/knee`))));
    const fall = unit(add(mul(turn(out, UP, sway(`${key}/fall`) * 1.5), 1), mul(DOWN, 0.25 + 0.5 * rnd(`${key}/sag`))));
    const rest = height - len(sub(knee, foot));
    return axisSolid(plant, spec.bone, [foot, knee, add(knee, mul(fall, Math.min(rest, Math.max(0.02, (knee[1] - 0.01) / Math.max(-fall[1], 0.05)))))], [r, r * 0.9, r * 0.8], spec, i + 1);
  });
}

/** ✂️ Cut-back stubs: short upright stumps of `heightM`, as `rings` rings (each one repeated solid). */
export const stubs = (plant: Plant, scale: Scale, spec: Clump & { readonly rings: number }): VolumeSolid[] => ringed(plant, scale, spec, spec.rings, 0, 1);
/** 🌱️ Emerging shoots: pointed spears of `heightM` leaning out by `leanDeg`, as `rings` rings. */
export const shoots = (plant: Plant, scale: Scale, spec: Clump & { readonly rings: number; readonly leanDeg: number }): VolumeSolid[] => ringed(plant, scale, spec, spec.rings, spec.leanDeg, 0.25);

function ringed(plant: Plant, scale: Scale, spec: Clump, rings: number, leanDeg: number, taper: number): VolumeSolid[] {
  const frame = plant.frames[spec.bone]!;
  const r = Math.max(spec.thicknessM, featureOf(scale)) / 2;
  return Array.from({ length: rings }, (_, i) => {
    const key = `${spec.prefix}/ring/${i}`;
    const ring = rings === 1 ? spec.radiusM * 0.6 : (spec.radiusM * (i + 0.5)) / rings;
    const each = Math.max(1, Math.round((spec.count * (i + 0.5) * 2) / (rings * rings)));
    const yaw = rnd(`${key}/yaw`) * 6.283;
    const out: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    const foot = add(spec.centre, mul(out, ring));
    const d = unit(add(UP, mul(out, Math.tan(rad(leanDeg * ((i + 0.5) / rings))))));
    const height = spec.heightM * (1 - 0.35 * (i / rings)) * (0.85 + 0.3 * rnd(`${key}/h`));
    return { ...axisSolid(plant, spec.bone, [foot, add(foot, mul(d, height))], [r, Math.max(r * taper, featureOf(scale) / 4)], spec, i + 1), ...(each > 1 ? { repeat: stepped(frame, each, spec.centre, UP, (2 * Math.PI) / each) } : {}) };
  });
}

/** 🥬️ A rosette: `tiers` rings of blades of an {@link outline} about the plumb line through `centre`, the outer lying at `spreadDeg` from it and the inner standing steeper; `count` blades in all. */
export function rosette(plant: Plant, _scale: Scale, spec: Dress & { readonly bone: Slug; readonly centre: Vec; readonly blade: readonly Vector2[]; readonly count: number; readonly tiers: number; readonly spreadDeg: number; readonly thicknessM?: number }): VolumeSolid[] {
  const frame = plant.frames[spec.bone]!;
  const thick = spec.thicknessM ?? 0.001;
  return Array.from({ length: spec.tiers }, (_, i) => {
    const each = Math.max(2, Math.round(spec.count / spec.tiers));
    const yaw = i * 0.7 + rnd(`${spec.prefix}/rosette/${i}`);
    const side: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    const lay = turn(UP, cross(UP, side), -rad(spec.spreadDeg * (1 - (0.6 * i) / spec.tiers)));
    const size = 1 - (0.35 * i) / spec.tiers;
    return { ...base(spec, spec.bone, i + 1), sheet: true, kind: "extrude" as const, profile: spec.blade, plane: "xy" as const, from: q4(-thick / 2), to: q4(thick / 2), transform: { translation: v4(local(frame, spec.centre)), rotation: facing(frame, lay, cross(UP, side)), scale: [q4(size), q4(size), 1] as [number, number, number] }, repeat: stepped(frame, each, spec.centre, UP, (2 * Math.PI) / each) };
  });
}

/** 🍇️ A bare vine stem through the world points `path` on a bone: a loft of `radiusM` tapering to `tipRadiusM` that winds about the path by `windM` every `turnM` (a twiner; 0 for a straight cane), returned as a {@link Twig} so that {@link nodes}, {@link buds} and {@link fruit} work on it. */
export function vine(plant: Plant, scale: Scale, spec: { readonly key: string; readonly bone: Slug; readonly path: readonly Vec[]; readonly radiusM: number; readonly tipRadiusM: number; readonly windM?: number; readonly turnM?: number; readonly stepM?: number }): Twig {
  const length = pathLength(spec.path);
  const steps = Math.max(spec.path.length - 1, Math.round(length / (spec.stepM ?? 0.25)));
  const minR = featureOf(scale) / 2;
  const path = Array.from({ length: steps + 1 }, (_, i) => {
    const at = along(spec.path, spec.path.map(() => 0), (length * i) / steps);
    const side = square(at.d, UP);
    const phase = ((length * i) / steps / (spec.turnM ?? 1)) * 2 * Math.PI + rnd(`${spec.key}/wind`) * 6.283;
    return add(at.p, mul(add(mul(side, Math.cos(phase)), mul(cross(at.d, side), Math.sin(phase))), (spec.windM ?? 0) * Math.min(1, i / 2)));
  });
  return { key: spec.key, bone: spec.bone, order: 1, path, radii: tapered(Math.max(spec.radiusM, minR), Math.max(spec.tipRadiusM, minR), steps), lengthM: pathLength(path) };
}
//#endregion

//#region 📄️ The file
/** 🧩️ A part from its solids per scale (an absent scale is an empty body: below the printable feature, and `decisions` says so). */
export const part = (id: Slug, title: Text, pivot: "centre" | "base", massKg: number, scales: Partial<Record<Scale, readonly VolumeSolid[]>>, decisions: Text, region?: Slug): Part => ({ id, title, pivot, ...(region === undefined ? {} : { region }), massKg, scales: Object.fromEntries(SCALES.map((s) => [s, { body: scales[s] ?? [] } satisfies PartScale])) as unknown as Part["scales"], decisions });

/** 👗️ A look: `share` and `size` as constants or [begin, end] courses, and the material or the pair blended over the stage. */
export const look = (share: Course, size: Course = 1, material?: Slug | readonly Slug[]): Look => ({ share, size, ...(material === undefined ? {} : { material }) });

/** 📅️ The stages of the habitat calendar of the plant (`🌱️habitat/🔣️.json`), in order: the ids and titles a season file must use, and the descriptions to build from. */
export const calendar = (plant: Plant): readonly { readonly id: Slug; readonly title: Text; readonly description: Text }[] => (JSON.parse(readFileSync(join(plant.folder, "🌱️habitat/🔣️.json"), "utf8")) as { habitat: { calendar: { id: Slug; title: Text; description: Text }[] } }).habitat.calendar;

/** 🌸️ The body of the calendar stage `id`, titled as the calendar titles it; refuses an id the calendar lacks. */
export function stage(plant: Plant, id: Slug, tissues: StageBody["tissues"], parts: StageBody["parts"], notes: Text): StageBody {
  const entry = calendar(plant).find((candidate) => candidate.id === id);
  if (entry === undefined) throw new Error(`${plant.id}: "${id}" is no stage of the habitat calendar (${calendar(plant).map((c) => c.id).join(", ")})`);
  return { stage: id, title: entry.title, tissues, parts, notes };
}

/** 🧱️ A seasonal material with a daylight colour; leaf-like by default (emissivity 0.96, authored estimate). */
export const tint = (id: Slug, title: Text, colour: string, more: Partial<Material> = {}): Material => ({ id, title, emissivity: 0.96, colour, source: "authored-estimate", ...more });

/** 📊️ The census of a season at a scale: per stage the solids of the asset that stay (tissues at their largest share) and of the parts shown, and the total against the budget. */
export function census(plant: Plant, season: Season, scale: Scale): { readonly stage: Slug; readonly asset: number; readonly parts: number; readonly total: number }[] {
  const volume = plant.asset.volumes[`${scale}`];
  const body = volume.status === "authored" ? volume.body : [];
  const most = (c: Course): number => (typeof c === "number" ? c : Math.max(...c));
  return season.stages.map((stage) => {
    const kept = body.reduce((sum, solid) => {
      const tissue = season.tissues.find((t) => t.materials.includes(solid.material) && (t.ids === undefined || t.ids.some((id) => (id.endsWith("$") ? solid.id === id.slice(0, -1) : solid.id.startsWith(id)))));
      return sum + (tissue === undefined ? 1 : most(stage.tissues[tissue.id]?.share ?? 1));
    }, 0);
    const added = season.parts.reduce((sum, p) => sum + (stage.parts[p.id] === undefined ? 0 : most(stage.parts[p.id]!.share) * p.scales[`${scale}`].body.length), 0);
    return { stage: stage.stage, asset: Math.round(kept), parts: Math.round(added), total: Math.round(kept + added) };
  });
}

/** 💾️ Writes `🍂️season/🔣️.json` of the plant (or `to`) with the swatches of the common palette (`r7/palette.ts`, whatever the generator states), one solid a line, numbers as authored (the kit rounds to 4 decimals); returns the path and the size in bytes. Refuses a solid id used twice in a scale or already used by the asset. */
export function writeSeason(plant: Plant, season: Season, to?: string): { readonly path: string; readonly bytes: number } {
  for (const scale of SCALES) {
    const seen = new Set<Slug>(plant.levels[scale].ids);
    for (const p of season.parts) for (const solid of p.scales[`${scale}`].body) {
      if (seen.has(solid.id)) throw new Error(`${plant.id} 1:${scale}: solid id "${solid.id}" of part "${p.id}" is used twice`);
      seen.add(solid.id);
    }
  }
  const document: SeasonDocument = { $schema: "../../../../🧬️schema/🍂️season/🔣️.json", version: "semio.staffage-season/v1", season: { ...season, swatches: tableOf(plant.asset, season) as Season["swatches"] } };
  const lines = JSON.stringify(document, (key, value) => (key === "body" && Array.isArray(value) ? value.map((solid) => `\u0000${JSON.stringify(solid)}\u0000`) : value), 1).replace(/"\\u0000(.*?)\\u0000"/gu, (_, solid: string) => JSON.parse(`"${solid}"`) as string);
  const path = to ?? join(plant.folder, "🍂️season/🔣️.json");
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, `${lines}\n`);
  return { path, bytes: Buffer.byteLength(lines) + 1 };
}
//#endregion
