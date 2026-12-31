/** 🧱️ The seasons of the clipped privet hedge (Ligustrum vulgare): `node privet-hedge.ts [out.json]` writes `🗂️catalog/🌳️vegetation/privet-hedge/🍂️season/🔣️.json`.
 *
 * Wild privet is semi-evergreen: in winter the wall thins and shows what clipping made of it, upright stems with ascending opposite branches that end in a brush of short twigs at the clipped faces, with the remaining olive to bronze leaves and a few black berries. The opaque wall of the asset cannot thin, so the thin winter hedge and the leafing-out are drawn from this twigwork and its leaves; from summer to late autumn the authored wall carries panicles, berries and turning leaves on its skin.
 *
 * @see ./skin.ts — places on the faces of the wall
 * @see ../kit/🟦️.ts — the season kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, axisSolid, blob, blossom, census, cross, facing, local, look, mul, outline, part, readPlant, rnd, SCALES, square, stage, stepped, sub, sway, tint, turn, twigSolids, unit, UP, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { woodOf } from "../r8/asset.ts";
import { inLeaves, PRIVET } from "../r8/hedge.ts";
import { mottle, scatter, skinOf, strew, type Skin, type Spot } from "./skin.ts";
import { keepSwatches } from "../r8/asset.ts";

const whole = readPlant("privet-hedge");
const plant = { ...whole, levels: Object.fromEntries(Object.entries(whole.levels).map(([s, level]) => [s, { ...level, masses: level.masses.filter((mass) => /^(block|hedge)/u.test(mass.id)) }])) as unknown as typeof whole.levels };
const FINE: readonly Scale[] = [50, 100, 200];
const skins = Object.fromEntries(FINE.map((s) => [s, plant.levels[s].masses.map((m) => skinOf(plant, s, m.id, 6))])) as Record<Scale, Skin[]>;

const PROFILE: readonly (readonly [number, number])[] = [[0.2, 0.3], [0.225, 0.345], [0.27, 0.367], [0.36, 0.375], [0.7, 0.367], [1.1, 0.352], [1.5, 0.337], [1.8, 0.325], [1.9, 0.32], [1.95, 0.31], [1.978, 0.292], [1.993, 0.262], [2, 0.225]];
/** 📐️ Half the thickness of the clipped wall at a height, from the sections of the blocks of the asset. */
function halfThickness(y: number): number {
  if (y < PROFILE[0]![0] || y > 2) return 0;
  const i = Math.max(1, PROFILE.findIndex(([h]) => h >= y));
  const [[y0, w0], [y1, w1]] = [PROFILE[i - 1]!, PROFILE[i]!];
  return w0 + ((w1 - w0) * (y - y0)) / Math.max(y1 - y0, 1e-9);
}
/** 🔲️ Half the thickness of the wall at a place along it: the end masses round off as super-ellipses. */
const faceAt = (x: number, y: number): number => halfThickness(y) * (1 - Math.min(1, Math.max(0, (Math.abs(x) - 1.665) / 0.335)) ** 6) ** (1 / 6);
/** ✂️ Whether a point lies inside the clipped wall, `inset` metres under its skin. */
const within = (p: Vec, inset: number): boolean => Math.abs(p[0]) <= 2 - inset && p[1] >= 0.2 + inset && p[1] <= 2 - inset && Math.abs(p[2]) <= halfThickness(p[1]) - inset;
/** 📏️ How far a ray runs from a point inside the wall to the shears, at most `most`. */
function toShears(p: Vec, d: Vec, most: number, inset = 0.012): number {
  let run = 0;
  while (run < most && within(add(p, mul(d, run + 0.01)), inset)) run += 0.01;
  return run;
}

/** 🌿️ A branch of the twigwork: its bone, centre line, radii and length. */
type Branch = { readonly key: string; readonly bone: string; readonly path: readonly Vec[]; readonly radii: readonly number[]; readonly lengthM: number; readonly out: Vec };

/** 🪜️ The twigwork of the hedge at a scale, a besom on every stem: the stem runs on as an upright leader to the clipped top, `besom` further uprights leave it low and steep, and every upright bears short, steeply ascending branches in opposite pairs, each pair turned a quarter from the one below, that end at the shears. */
function twigwork(s: Scale, spec: { readonly everyM: number; readonly besom: number; readonly leaderM: number; readonly branchM: number; readonly tipM: number }): { readonly leaders: Branch[]; readonly branches: Branch[] } {
  const leaders: Branch[] = [];
  const branches: Branch[] = [];
  const top = 1.975;
  const pairs = (key: string, bone: string, path: readonly Vec[], from: number): void => {
    const phase = rnd(`${key}/phase`) * 6.283;
    const at = (y: number): Vec => {
      const i = Math.max(1, path.findIndex((q) => q[1] >= y));
      const [a, b] = [path[i - 1]!, path[i === 0 ? 1 : i]!];
      const t = (y - a[1]) / Math.max(b[1] - a[1], 1e-9);
      return add(mul(a, 1 - t), mul(b, t));
    };
    for (let j = 0, y = from + spec.everyM * rnd(`${key}/first`); y < 1.86; j++, y += spec.everyM * (0.7 + 0.6 * rnd(`${key}/${j}/gap`))) for (const k of [0, 1]) {
      const id = `${key}/${j}.${k}`;
      const node = at(y);
      const azimuth = phase + (j * Math.PI) / 2 + k * Math.PI + sway(`${id}/az`) * 0.4;
      const rise = ((60 + 12 * sway(`${id}/rise`)) * Math.PI) / 180;
      const d = unit([Math.cos(azimuth) * Math.cos(rise), Math.sin(rise), Math.sin(azimuth) * Math.cos(rise)]);
      const length = toShears(node, d, 0.42 * (0.7 + 0.6 * rnd(`${id}/len`)));
      if (length < 0.12) continue;
      const end = add(node, mul(d, length));
      const mid = add(add(node, mul(d, length * 0.5)), [Math.cos(azimuth) * 0.05 * length, -0.03 * length, Math.sin(azimuth) * 0.05 * length]);
      branches.push({ key: id, bone, path: [node, mid, end], radii: [spec.branchM, (spec.branchM + spec.tipM) / 2, spec.tipM], lengthM: length, out: unit(sub(end, mid)) });
    }
  };
  for (const stem of plant.levels[s].wood) {
    const bone = stem.bone.replace("stem", "block");
    const low = stem.path.filter((q) => q[1] >= 0.19);
    const foot = stem.path[stem.path.length - 1]!;
    const key = `privet/${stem.id}`;
    const lean: Vec = [sway(`${key}/lx`) * 0.08, 0, sway(`${key}/lz`) * 0.06];
    const steps = 5;
    const upper = Array.from({ length: steps }, (_, i): Vec => {
      const t = (i + 1) / steps;
      const y = foot[1] + (top - foot[1]) * t;
      const z = foot[2] + lean[2] * t + 0.025 * Math.sin(t * 4 + rnd(`${key}/pz`) * 6.283);
      return [foot[0] + lean[0] * t + 0.025 * Math.sin(t * 5 + rnd(`${key}/px`) * 6.283), y, Math.sign(z) * Math.min(Math.abs(z), halfThickness(y) - 0.07)];
    });
    const cut = stem.path.findIndex((q) => q[1] > 0.2);
    const [under, over] = [stem.path[Math.max(0, cut - 1)]!, stem.path[Math.max(0, cut)]!];
    const open: Vec = add(under, mul(sub(over, under), (0.2 - under[1]) / Math.max(over[1] - under[1], 1e-9)));
    const path = [...(low.some((q) => q[1] <= 0.2) || cut <= 0 ? low : [open, ...low]), ...upper];
    const r0 = stem.radii[stem.radii.length - 1]!;
    const radii = path.map((q) => (q[1] <= foot[1] ? r0 : spec.leaderM + (r0 - spec.leaderM) * (1 - (q[1] - foot[1]) / (top - foot[1])) ** 1.3));
    leaders.push({ key, bone, path, radii, lengthM: top - path[0]![1], out: UP });
    pairs(key, bone, path, 0.3);
    for (let b = 0; b < spec.besom; b++) {
      const id = `${key}/besom-${b}`;
      if (rnd(`${id}/there`) > 0.75) continue;
      const y0 = foot[1] + 0.05 + 0.5 * rnd(`${id}/y`);
      const start = upper.find((q) => q[1] >= y0) ?? upper[0]!;
      const azimuth = rnd(`${id}/az`) * 6.283;
      const reach = 0.1 + 0.16 * rnd(`${id}/reach`);
      const side = Array.from({ length: 5 }, (_, i): Vec => {
        const t = i / 4;
        const y = start[1] + (top - start[1]) * t;
        const ease = 1 - (1 - t) ** 2.2;
        const [x, z] = [start[0] + Math.cos(azimuth) * reach * ease, start[2] + Math.sin(azimuth) * reach * ease];
        return [Math.max(-1.96, Math.min(1.96, x)), y, Math.sign(z) * Math.min(Math.abs(z), halfThickness(y) - 0.04)];
      });
      const sr = Math.max(spec.leaderM, r0 * 0.6);
      leaders.push({ key: id, bone, path: side, radii: side.map((_, i) => sr + (spec.leaderM - sr) * (i / 4)), lengthM: top - start[1], out: UP });
      pairs(id, bone, side, start[1] + 0.25);
    }
  }
  return { leaders, branches };
}

const lofts = (branches: readonly Branch[], dress: Dress): VolumeSolid[] => branches.map((b, i) => axisSolid(plant, b.bone, b.path, b.radii, dress, i + 1));

/** 🪟️ The twigwork as it shows in the thinned wall: every branch laid into the long face it grows towards, a few millimetres under the skin, so that it stands before the body of the wall instead of inside it; an upright that carries branches to both faces shows in both. Every piece is as thick as the scale prints. */
const inFace = (branches: readonly Branch[], leastM: number, both: boolean): Branch[] => branches.flatMap((b) => {
  const end = b.path[b.path.length - 1]!;
  return (both ? [-1, 1] : [Math.sign(end[2]) || 1]).map((side) => {
    const path = b.path.map((p): Vec => { const [x, y] = [Math.max(-1.94, Math.min(1.94, p[0])), Math.min(p[1], 1.965)]; return [x, y, y < 0.21 ? p[2] : side * (faceAt(x, y) - 0.004)]; });
    return { ...b, key: both && side > 0 ? `${b.key}/far` : b.key, path, radii: b.radii.map((r) => Math.max(r, leastM)), out: [0, 0, side] as Vec };
  });
});

/** 🍃️ Narrow leaves in opposite pairs on the outer part of the twigs of a face: `pairs` pairs a twig on the share `share` of them, each leaf a flat body of `lengthM` lying in the face and pointing forward along its twig. */
function pairsOn(branches: readonly Branch[], dress: Dress, lengthM: number, pairs: number, seed: string, share: number, slim = 0.16): VolumeSolid[] {
  const solids: VolumeSolid[] = [];
  for (const b of branches) {
    if (rnd(`${seed}/${b.key}`) >= share) continue;
    const [from, to] = [b.path[Math.max(0, b.path.length - 2)]!, b.path[b.path.length - 1]!];
    const along = unit(sub(to, from));
    const across = unit(cross(along, b.out));
    for (let k = 0; k < pairs; k++) for (const side of [-1, 1]) {
      const node = add(to, mul(along, -lengthM * (0.25 + 0.95 * k)));
      const d = unit(add(mul(along, 0.74), mul(across, side * 0.67)));
      const size = lengthM * (0.8 + 0.4 * rnd(`${seed}/${b.key}/${k}/${side}`));
      const [centre, tip] = [add(node, mul(d, size * 0.5)), add(node, mul(d, size))];
      if (tip[1] > 1.985 || tip[1] < 0.24 || Math.abs(tip[0]) > 1.96) continue;
      const z = faceAt(centre[0], centre[1]) - 0.002;
      solids.push(blob(plant, b.bone, [centre[0], centre[1], b.out[2] * z], d, b.out, [size / 2, size * slim, 0.0065], dress, solids.length + 1));
    }
  }
  return solids;
}

/** 🪥️ The brush of short twigs a clipped branch ends in: one twig repeated up the outer part of the branch on a spiral, ending under the shears. */
function brush(branches: readonly Branch[], dress: Dress, twigM: number, radiusM: number, everyM: number): VolumeSolid[] {
  return branches.flatMap((b, i) => {
    const count = Math.floor((b.lengthM * 0.6) / everyM);
    if (count < 2 || rnd(`brush/${b.key}`) >= 0.4) return [];
    const frame = plant.frames[b.bone]!;
    const [mid, end] = [b.path[1]!, b.path[2]!];
    const axis = unit(sub(end, mid));
    const from = add(end, mul(axis, -(count * everyM + twigM * 0.7)));
    const side = turn(square(axis, UP), axis, rnd(`${b.key}/brush`) * 6.283);
    const d = unit(add(mul(axis, 0.72), mul(side, 0.7)));
    const twig = axisSolid(plant, b.bone, [from, add(from, mul(d, twigM))], [radiusM, radiusM * 0.8], { ...dress, prefix: `${dress.prefix}` }, i + 1);
    return [{ ...twig, slender: true as const, repeat: stepped(frame, count, from, axis, 2.2, everyM) }];
  });
}

/** 🌿️ The silhouette of a leafy shoot in its own plane: the twig along x from 0 to `lengthM`, leaves in opposite pairs every `stepM` as forward-pointing teeth reaching `widthM` across, joined by a body a quarter as wide, so that the shoot prints as one filled shape with a leafy edge where single leaves of 3 to 5 cm would print as black strokes. */
function shootOutline(lengthM: number, widthM: number, stepM: number): ReturnType<typeof outline> {
  const n = Math.max(2, Math.round(lengthM / stepM));
  const [step, w] = [lengthM / n, widthM / 2];
  const upper: [number, number][] = [[0, w * 0.2]];
  for (let i = 0; i < n; i++) upper.push([step * (i + 0.12), w * 0.26], [step * (i + 0.5), w * (0.78 + 0.22 * Math.sin(i * 2.4))], [step * (i + 1.02), w * (0.86 + 0.14 * Math.cos(i * 1.7))], [step * (i + 0.98), w * 0.3]);
  upper.push([lengthM + step * 0.55, 0]);
  return [...upper, ...upper.slice(0, -1).reverse().map(([x, y]) => [x, -y] as [number, number])].map(([x, y]) => [Math.round(x * 1e4) / 1e4, Math.round(y * 1e4) / 1e4]) as unknown as ReturnType<typeof outline>;
}
/** 📏️ The straight runs that carry leaves: the outer three quarters of every branch and, of `leaderShare` of them, the upper runs of the uprights. */
function runs(work: { readonly leaders: readonly Branch[]; readonly branches: readonly Branch[] }, leaderShare: number): { readonly key: string; readonly bone: string; readonly from: Vec; readonly to: Vec }[] {
  const outer = work.branches.map((b) => ({ key: b.key, bone: b.bone, from: add(b.path[2]!, mul(unit(sub(b.path[2]!, b.path[1]!)), -b.lengthM * 0.75)), to: b.path[2]! }));
  const upright = work.leaders.flatMap((l) => l.path.slice(-5).slice(0, -1).map((a, i) => ({ key: `${l.key}/run-${i}`, bone: l.bone, from: a, to: l.path.slice(-5)[i + 1]! }))).filter((r) => r.from[1] > 0.3 && rnd(`run/${r.key}`) < leaderShare);
  return [...outer, ...upright];
}
/** 🍃️ Leafy shoots along straight runs of the twigwork: one flat silhouette a run, its plane holding the twig and turned to the long faces of the hedge, so that it holds on at every size; on the share `crossed` of the runs the same silhouette stands a quarter turn about the twig as a second solid of the same organ, for the views along the first. */
function leafy(all: ReturnType<typeof runs>, dress: Dress, widthM: number, stepM: number, seed: string, share: number, crossed: number): VolumeSolid[] {
  return all.filter((r) => rnd(`${seed}/${r.key}`) < share).flatMap((r, i) => {
    const frame = plant.frames[r.bone]!;
    const axis = unit(sub(r.to, r.from));
    const length = Math.hypot(...sub(r.to, r.from));
    if (length < 2 * stepM) return [];
    const profile = shootOutline(length - stepM * 0.6, widthM * (0.8 + 0.4 * rnd(`${seed}/${r.key}/w`)), stepM);
    const across = turn(square(axis, [1, 0, 0]), axis, sway(`${seed}/${r.key}/roll`) * 0.5);
    const sheet = (y: Vec, prefix: string): VolumeSolid => ({ id: `${prefix}-${String(i + 1).padStart(3, "0")}`, bone: r.bone, material: dress.material, role: "body" as const, tone: dress.tone, sheet: true as const, kind: "extrude" as const, profile, plane: "xy" as const, from: -0.0004, to: 0.0004, transform: { translation: local(frame, r.from).map((v) => Math.round(v * 1e4) / 1e4) as [number, number, number], rotation: facing(frame, axis, y) } });
    return rnd(`${seed}/${r.key}/crossed`) < crossed ? [sheet(across, dress.prefix), sheet(cross(axis, across), `${dress.prefix}x`)] : [sheet(across, dress.prefix)];
  });
}

/** 🥚️ One body at the end of a branch: leaves that print only as a tuft. */
const tufts = (branches: readonly Branch[], dress: Dress, lengthM: number, widthM: number, seed: string, share: number): VolumeSolid[] => branches.filter((b) => rnd(`${seed}/${b.key}`) < share).map((b, i) => blob(plant, b.bone, add(b.path[2]!, mul(b.out, -lengthM * 0.45)), b.out, UP, [lengthM / 2, widthM / 2, widthM / 2], dress, i + 1));

/** 🧤️ A sleeve of small leaves about the outer two thirds of every branch: one long body a branch. */
const sleeves = (branches: readonly Branch[], dress: Dress, thickM: number): VolumeSolid[] => branches.filter((b) => rnd(`sleeved/${b.key}`) < 0.8).map((b, i) => {
  const [mid, end] = [b.path[1]!, b.path[2]!];
  const axis = unit(sub(end, mid));
  const half = b.lengthM * 0.34;
  const thick = thickM * (0.85 + 0.4 * rnd(`sleeve/${b.key}`));
  return blob(plant, b.bone, add(end, mul(axis, -half * 0.98)), axis, UP, [half, thick / 2, thick / 2], dress, i + 1);
});
/** 🕯️ Upright cones on the skin of the wall: panicles. */
const cones = (spots: readonly Spot[], dress: Dress, lengthM: readonly [number, number], widthM: number): VolumeSolid[] => spots.map((spot, i) => {
  const length = lengthM[0] + (lengthM[1] - lengthM[0]) * rnd(`${spot.key}/l`);
  const d = unit(add(spot.out, [sway(`${spot.key}/x`) * 0.2, 0, sway(`${spot.key}/z`) * 0.2]));
  const foot = add(spot.p, mul(spot.n, -0.004));
  return axisSolid(plant, spot.bone, [foot, add(foot, mul(d, length * 0.4)), add(foot, mul(d, length))], [widthM * 0.36, widthM / 2, widthM * 0.2], dress, i + 1);
});
/** 🟤️ Shoot ends that turned, lying in the skin of the wall: the silhouette of a twig end with pairs of narrow leaves, pointing up and out. */
const flecks = (spots: readonly Spot[], dress: Dress, lengthM: number): VolumeSolid[] => spots.map((spot, i) => {
  const length = lengthM * (0.8 + 0.5 * rnd(`${spot.key}/s`));
  const along = square(spot.n, [sway(`${spot.key}/x`) * 0.8, 1, sway(`${spot.key}/z`) * (Math.abs(spot.n[1]) > 0.6 ? 1.6 : 0.2)]);
  const frame = plant.frames[spot.bone]!;
  const foot = add(add(spot.p, mul(spot.n, 0.002)), mul(along, -length / 2));
  return { id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, bone: spot.bone, material: dress.material, role: "body" as const, tone: dress.tone, sheet: true as const, kind: "extrude" as const, profile: shootOutline(length, length * 0.62, length / 2), plane: "xy" as const, from: -0.006, to: 0.001, transform: { translation: local(frame, foot).map((v) => Math.round(v * 1e4) / 1e4) as [number, number, number], rotation: facing(frame, along, cross(spot.n, along)) } };
});

const onTop = (faces: number) => (p: Vec, n: Vec): number => (n[1] > 0.6 ? 0.55 + 0.45 * mottle(p, 0.5, "top") : n[1] < -0.3 || Math.abs(n[0]) > 0.6 ? 0 : faces * mottle(p, 0.6, "face"));
/** 📍️ Places in the leafy skin of the plant, thinned by the drifts of {@link mottle}. */
const skinPlaces = (s: Scale, seed: string, count: number, apartM: number, weight: (p: Vec, n: Vec) => number): Spot[] => (s > 100 ? scatter(plant, skins[s], { seed, count, apartM, inside: [], weight }) : inLeaves(whole, s as 50 | 100, PRIVET, seed, apartM).filter((f) => rnd(`${f.key}/keep`) < weight(f.p, f.n)).slice(0, count).map((f) => ({ ...f, axis: f.n, out: unit(add(f.n, mul(UP, 0.8))), r: 0, order: 0, exposure: 1, skin: "wall" }) as unknown as Spot));
const flowering = (s: Scale, count: number, apartM: number) => s <= 100 ? skinPlaces(s, "panicle", 999, apartM * 1.45, (p, n) => 1.25 * mottle(p, 0.6, "panicles") * (n[1] > 0.6 ? 1 : 0.9 * Math.max(0.15, (p[1] - 0.5) / 1.5))) : scatter(plant, skins[s], { seed: "panicle", count, apartM, lift: 0.8, weight: onTop(0.22), inside: [] });
const turning = (s: Scale, seed: string, count: number, apartM: number) => s <= 100 ? skinPlaces(s, seed, 999, apartM * 1.4, (p, n) => (n[1] < -0.3 ? 0 : 0.05 + 0.4 * mottle(p, 0.45, seed))) : scatter(plant, skins[s], { seed, count, apartM, inside: [], weight: (p, n) => (n[1] < -0.3 || Math.abs(n[0]) > 0.6 ? 0 : 0.2 + 0.8 * mottle(p, 0.45, seed)) });

const works = { 50: twigwork(50, { everyM: 0.42, besom: 2, leaderM: 0.006, branchM: 0.0045, tipM: 0.003 }), 100: twigwork(100, { everyM: 0.5, besom: 2, leaderM: 0.01, branchM: 0.007, tipM: 0.005 }), 200: twigwork(200, { everyM: 0.6, besom: 2, leaderM: 0.02, branchM: 0.012, tipM: 0.01 }) };

const FINEST = { 50: 0.0055, 100: 0.0105, 200: 0.021 };
const faced = Object.fromEntries(FINE.map((scale) => [scale, { leaders: inFace(works[scale as 50 | 100 | 200].leaders, FINEST[scale as 50 | 100 | 200], true), branches: inFace(works[scale as 50 | 100 | 200].branches, FINEST[scale as 50 | 100 | 200], false) }])) as Record<50 | 100 | 200, { leaders: Branch[]; branches: Branch[] }>;

const twig = { material: "privet-twig", tone: 0.45 };
const olive = { material: "privet-leaf-winter", tone: 0.5 };
const young = { material: "privet-leaf-young", tone: 0.78 };
const cream = { material: "privet-flower", tone: 0.92 };
const berry = { material: "privet-berry", tone: 0.2 };
const gold = { material: "privet-leaf-yellow", tone: 0.82 };
const purple = { material: "privet-leaf-bronze", tone: 0.4 };
const fallen = { material: "privet-litter", tone: 0.6 };
const white = { material: "privet-snow", tone: 0.96 };

const pillows = (s: Scale, depthM: number): VolumeSolid[] => (s === 500 ? [blob(plant, "root-plate", [0, 1.99, 0], [1, 0, 0], UP, [1.96, depthM, 0.3], { ...white, prefix: "snow" }, 1)] : PRIVET.stems.map((x, i) => blob(plant, `block-${i + 1}`, [x, 1.985, 0], [1, 0, 0], UP, [0.33, depthM, 0.29], { ...white, prefix: "snow" }, i + 1)));

const own = woodOf("privet-hedge");
const [wood50, wood100] = [own[50]!, own[100]!];
/** 📌️ The shoot ends as branches, for what sits on them. */
const tipsOf = (twigs: typeof wood50): Branch[] => twigs.filter((t) => t.key.includes("/")).map((t) => ({ key: t.key, bone: t.bone, path: t.path.slice(-3), radii: t.radii.slice(-3), lengthM: t.lengthM, out: unit(sub(t.path.at(-1)!, t.path.at(-2)!)) }));
const parts = [
  part("twigwork", { en: "Clipped twigwork showing in the thinned faces: upright stems and ascending opposite branches", de: "Geschnittenes Zweigwerk, das in den gelichteten Flächen sichtbar wird: aufrechte Stämmchen und aufsteigende gegenständige Äste" }, "base", 60, {
    50: twigSolids(plant, wood50, { ...twig, prefix: "branch" }),
    100: twigSolids(plant, wood100, { ...twig, prefix: "branch" }),
  }, { en: "The twigs that fan out inside the leafy skin and show when it thins. 1:50: every one of the 24 stems runs on as two uprights to the shears, which bear opposite, steep shoots of 11 mm every 24 cm; 1:100: one upright, shoots of 21 mm every 36 cm; 1:200: none, the block alone stands; 1:500: twigs of a centimetre lie far below the printable 100 mm, the wall stays as one body in its winter colour.", de: "Die Wand bleibt zu jeder Jahreszeit ein Körper; wenn sie sich lichtet, liegt das Zweigwerk, das dann durchscheint, in ihren beiden Längsflächen, wenige Millimeter unter der Haut.  1:50: jedes der 24 Stämmchen läuft als zwei aufrechte Triebe bis zur Schere weiter, die alle 24 cm gegenständige, steile Triebe von 11 mm tragen; 1:100: ein aufrechter Trieb, Seitentriebe von 21 mm alle 36 cm; 1:200: keine, der Block allein steht; 1:500: zentimeterdicke Zweige liegen weit unter den druckbaren 100 mm, die Wand bleibt als ein Körper in ihrer Winterfarbe." }, "stem-bark"),
  part("winter-leaves", { en: "Remaining narrow winter leaves", de: "Verbliebene schmale Winterblätter" }, "base", 6, {
    200: pairsOn(faced[200].branches, { ...olive, prefix: "kept" }, 0.15, 1, "kept", 0.6, 0.2),
  }, { en: "1:50 and 1:100: none, the leaves of the skin itself stay or unfold; 1:200: one pair drawn 15 cm on six in ten; 1:500: the colour of the wall.", de: "1:50 und 1:100: keine, die Blätter der Haut selbst bleiben oder entfalten sich; 1:200: ein Paar, 15 cm gezeichnet, an sechs von zehn; 1:500: die Farbe der Wand." }, "leaf-face"),
  part("young-leaves", { en: "Fresh light green young leaves at the twig ends", de: "Frische hellgrüne junge Blätter an den Zweigenden" }, "base", 8, {
    200: pairsOn(faced[200].branches, { ...young, prefix: "young" }, 0.14, 1, "young", 0.7, 0.21),
  }, { en: "1:50 and 1:100: none, the leaves of the skin itself stay or unfold; 1:200: one pair drawn 14 cm; 1:500: the wall lightens.", de: "1:50 und 1:100: keine, die Blätter der Haut selbst bleiben oder entfalten sich; 1:200: ein Paar, 14 cm gezeichnet; 1:500: die Wand hellt auf." }, "leaf-face"),
  part("panicles", { en: "Upright creamy white panicles", de: "Aufrechte cremeweiße Rispen" }, "base", 2, {
    50: cones(flowering(50, 150, 0.1), { ...cream, prefix: "panicle" }, [0.11, 0.17], 0.05),
    100: cones(flowering(100, 84, 0.16), { ...cream, prefix: "panicle" }, [0.15, 0.2], 0.075),
    200: cones(flowering(200, 40, 0.2), { ...cream, prefix: "panicle" }, [0.09, 0.11], 0.05),
  }, { en: "1:50: some 150 cones drawn 11 to 17 cm (4 to 8 cm in the hedge), dense on the clipped top and sparse on the two faces, none on the ends; 1:100: some 80 of 15 to 20 cm; 1:200: 40 cones drawn 9 to 11 cm by 5 cm; 1:500: below the printable feature.", de: "1:50: rund 150 Kegel, 11 bis 17 cm gezeichnet (an der Hecke 4 bis 8 cm), dicht auf der geschnittenen Oberseite und spärlich an den beiden Flächen, keine an den Stirnseiten; 1:100: rund 80 von 15 bis 20 cm; 1:200: 40 Kegel, 9 bis 11 cm auf 5 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "leaf-face"),
  part("berries", { en: "Small upright clusters of berries", de: "Kleine aufrechte Beerenrispen" }, "base", 3, {
    50: blossom(plant, 50, flowering(50, 120, 0.1).map((spot) => ({ ...spot, p: add(spot.p, mul(spot.out, -0.03)) })), { ...berry, prefix: "berry", form: "raceme", flowerM: 0.026, count: 9, lengthM: 0.11, widthM: 0.07, hang: 0 }),
    100: cones(flowering(100, 60, 0.16), { ...berry, prefix: "berry" }, [0.1, 0.13], 0.07),
    200: cones(flowering(200, 30, 0.2), { ...berry, prefix: "berry" }, [0.07, 0.08], 0.05),
  }, { en: "1:50: 120 clusters of seven berries of 7 mm (drawn 10.5 mm) on 4 cm where panicles stood; 1:100: 60 clusters as bodies of 4.5 to 6 cm by 3.2 cm; 1:200: 30 bodies drawn 7 to 8 cm by 5 cm; 1:500: below the printable feature.", de: "1:50: 120 Rispen aus sieben Beeren von 7 mm (gezeichnet 10,5 mm) auf 4 cm, wo Blütenrispen standen; 1:100: 60 Rispen als Körper von 4,5 bis 6 cm auf 3,2 cm; 1:200: 30 Körper, 7 bis 8 cm auf 5 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "leaf-face"),
  part("winter-berries", { en: "Shrivelled berries left on the twigs", de: "An den Zweigen verbliebene schrumpelige Beeren" }, "base", 0.3, {
    50: blossom(plant, 50, tipsOf(wood50).filter((b) => rnd(`left/${b.key}`) < 0.12).map((b) => ({ key: `left/${b.key}`, p: b.path[2]!, axis: b.out, out: b.out, r: 0.003, bone: b.bone, order: 2, exposure: 1 })), { material: "privet-berry-shrivelled", tone: 0.22, prefix: "left", form: "raceme", flowerM: 0.0105, count: 5, lengthM: 0.035, widthM: 0.028, hang: 0.2 }),
    100: tipsOf(wood100).filter((b) => rnd(`left/${b.key}`) < 0.12).map((b, i) => blob(plant, b.bone, b.path[2]!, b.out, UP, [0.024, 0.014, 0.014], { material: "privet-berry-shrivelled", tone: 0.22, prefix: "left" }, i + 1)),
  }, { en: "1:50: at the end of one branch in eight a cluster of five berries of 7 mm (drawn 10.5 mm); 1:100: the cluster as one body of 4.8 by 2.8 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: am Ende jedes achten Asts eine Rispe aus fünf Beeren von 7 mm (gezeichnet 10,5 mm); 1:100: die Rispe als ein Körper von 4,8 auf 2,8 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "stem-bark"),
  part("yellow-leaves", { en: "Leaves turned yellow", de: "Gelb verfärbte Blätter" }, "centre", 0, {
    50: flecks(turning(50, "yellow", 95, 0.12), { ...gold, prefix: "yellow" }, 0.12),
    100: flecks(turning(100, "yellow", 50, 0.18), { ...gold, prefix: "yellow" }, 0.12),
    200: flecks(turning(200, "yellow", 22, 0.3), { ...gold, prefix: "yellow" }, 0.25),
  }, { en: "1:50: 95 shoot ends of yellow leaves, 8 to 12 cm long, lying in the faces and the top in drifts; 1:100: 50 of 12 to 20 cm; 1:200: 22 of 20 to 32 cm; 1:500: the colour of the wall.", de: "1:50: 95 Triebenden mit gelben Blättern, 8 bis 12 cm lang, in Zügen in den Flächen und der Oberseite; 1:100: 50 von 12 bis 20 cm; 1:200: 22 von 20 bis 32 cm; 1:500: die Farbe der Wand." }, "leaf-face"),
  part("bronze-leaves", { en: "Leaves turned bronze-purple", de: "Bronzeviolett verfärbte Blätter" }, "centre", 0, {
    50: flecks(turning(50, "bronze", 95, 0.12), { ...purple, prefix: "bronze" }, 0.12),
    100: flecks(turning(100, "bronze", 50, 0.18), { ...purple, prefix: "bronze" }, 0.12),
    200: flecks(turning(200, "bronze", 22, 0.3), { ...purple, prefix: "bronze" }, 0.25),
  }, { en: "1:50: 95 shoot ends of 8 to 12 cm in drifts of their own; 1:100: 50 of 12 to 20 cm; 1:200: 22 of 20 to 32 cm; 1:500: the colour of the wall.", de: "1:50: 95 Triebenden von 8 bis 12 cm in eigenen Zügen; 1:100: 50 von 12 bis 20 cm; 1:200: 22 von 20 bis 32 cm; 1:500: die Farbe der Wand." }, "leaf-face"),
  part("litter", { en: "Fallen leaves on the planting strip", de: "Falllaub auf dem Pflanzstreifen" }, "centre", 3, {
    50: strew(plant, skinOf(plant, 50, "mulch"), { ...fallen, prefix: "litter", seed: "litter", count: 110, apartM: 0.05, leafM: 0.05, widthM: 0.017 }),
    100: strew(plant, skinOf(plant, 100, "mulch"), { ...fallen, prefix: "litter", seed: "litter", count: 70, apartM: 0.08, leafM: 0.075, widthM: 0.026 }),
  }, { en: "1:50: 110 single leaves of 5 by 1.7 cm in drifts on the mulched strip under the hedge; 1:100: 70 leaves drawn 7.5 cm; 1:200 and 1:500: leaves of 5 cm do not print.", de: "1:50: 110 einzelne Blätter von 5 auf 1,7 cm in Zügen auf dem gemulchten Streifen unter der Hecke; 1:100: 70 Blätter, 7,5 cm gezeichnet; 1:200 und 1:500: 5 cm lange Blätter sind nicht druckbar." }),
  part("snow-top", { en: "Snow on the clipped top", de: "Schnee auf der geschnittenen Oberseite" }, "centre", 110, { 50: pillows(50, 0.07), 100: pillows(100, 0.07), 200: pillows(200, 0.08), 500: pillows(500, 0.1) }, { en: "1:50 to 1:200: one pillow of 7 to 8 cm on the top of each of the eight plants, overlapping into one ribbed slab that lies on the leader ends of the bare twigwork as on the wall; 1:500: one slab of 10 cm.", de: "1:50 bis 1:200: ein Kissen von 7 bis 8 cm auf der Oberseite jeder der acht Pflanzen, die zu einer gerippten Platte überlappen, die auf den Leittriebenden des kahlen Zweigwerks liegt wie auf der Wand; 1:500: eine Platte von 10 cm." }),
];

const wood = look(1);
const season: Season = {
  asset: "privet-hedge",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Twigwork built inside the clipped profile of the asset from its 24 stems with the opposite, ascending branching of Ligustrum vulgare, cut at the faces; skin parts set on the true surface of the wall; tuned by eye against descriptions of the species through the year (semi-evergreen thinning, bronze winter leaves, panicles in early summer, black berries into winter); sources in the habitat file.", de: "Zweigwerk im Schnittprofil des Assets aus dessen 24 Stämmchen mit der gegenständigen, aufsteigenden Verzweigung von Ligustrum vulgare aufgebaut und an den Flächen gekappt; Hautteile auf der wahren Oberfläche der Wand gesetzt; nach Augenmass an Beschreibungen der Art im Jahreslauf abgestimmt (halbimmergrünes Auslichten, bronzenes Winterlaub, Rispen im Frühsommer, schwarze Beeren bis in den Winter); Quellen in der Habitatdatei." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A clipped hedge of wild privet (Ligustrum vulgare) 4.0 m long and 2.0 m high: eight plants clipped into one flat-topped wall with tight shoulders, 0.75 m thick at the base and battered slightly to 0.65 m; only the lowest 0.20 m is open, showing three slender stems per plant over the mulched planting bed.", de: "Eine geschnittene Hecke aus Gewöhnlichem Liguster (Ligustrum vulgare), 4,0 m lang und 2,0 m hoch: acht Pflanzen, zu einer Wand mit flacher Oberseite und engen Schultern geschnitten, unten 0,75 m dick und leicht auf 0,65 m verjüngt; nur die untersten 0,20 m sind offen und zeigen drei schlanke Stämmchen je Pflanze über dem gemulchten Pflanzbeet." },
  materials: [
    tint("privet-leaf-lit", { en: "Leaves of the skin in the light", de: "Blätter der Haut im Licht" }, "#587f42"),
    tint("privet-leaf-fresh", { en: "Fresh green leaves", de: "Frischgrüne Blätter" }, "#6f9448"),
    tint("privet-leaf-deep", { en: "Shaded depth of the wall", de: "Beschattete Tiefe der Wand" }, "#28401f"),
    tint("privet-twig", { en: "Grey-brown twigs", de: "Graubraune Zweige" }, "#655c50", { emissivity: 0.94 }),
    tint("privet-leaf-winter", { en: "Olive to purplish bronze winter leaves", de: "Oliv bis violettbronzenes Winterlaub" }, "#605a3c"),
    tint("privet-wall-thin", { en: "Thinned wall: pale olive-grey with the depth of the twigwork behind", de: "Gelichtete Wand: fahles Olivgrau mit der Tiefe des Zweigwerks dahinter" }, "#9d977c"),
    tint("privet-wall-flush", { en: "Wall greening behind the young leaves", de: "Hinter dem jungen Laub ergrünende Wand" }, "#8fa262"),
    tint("privet-leaf-young", { en: "Fresh light green young leaves", de: "Frisches hellgrünes junges Laub" }, "#93b352"),
    tint("privet-leaf-autumn", { en: "Dull late-autumn leaves", de: "Stumpfes Spätherbstlaub" }, "#536338"),
    tint("privet-leaf-yellow", { en: "Yellow leaves", de: "Gelbe Blätter" }, "#c4b24c"),
    tint("privet-leaf-bronze", { en: "Bronze-purple leaves", de: "Bronzeviolette Blätter" }, "#6e4a4c"),
    tint("privet-leaf-dry", { en: "Dull, yellowing leaves in drought", de: "Stumpfes, vergilbendes Laub bei Trockenheit" }, "#7a8145"),
    tint("privet-bud", { en: "Greenish flower buds", de: "Grünliche Blütenknospen" }, "#c5cc96"),
    tint("privet-flower", { en: "Creamy white flowers", de: "Cremeweiße Blüten" }, "#efe9d0"),
    tint("privet-flower-spent", { en: "Spent buff panicles", de: "Verblühte, fahle Rispen" }, "#9c8858"),
    tint("privet-berry-green", { en: "Green berries", de: "Grüne Beeren" }, "#7d9a4d"),
    tint("privet-berry", { en: "Glossy black berries", de: "Glänzend schwarze Beeren" }, "#1e1c25"),
    tint("privet-berry-shrivelled", { en: "Shrivelled black berries", de: "Schrumpelige schwarze Beeren" }, "#2d262a"),
    tint("privet-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#a39450"),
    tint("privet-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "privet-bark": "#716859", "privet-leaf": "#3a592d", "privet-wood": "#d3be90", "bark-mulch": "#5c4433" },
  tissues: [
    { id: "wall", title: { en: "Clipped wall of leaves", de: "Geschnittene Laubwand" }, materials: ["privet-leaf"], ids: ["block"], regions: ["leaf-face", "leaf-core"], strokes: ["core"], pivot: "centre" },
    { id: "leaf-texture", title: { en: "Leafy shoot ends of the skin in the shade", de: "Belaubte Triebenden der Haut im Schatten" }, materials: ["privet-leaf"], ids: ["dim-", "shoot"], pivot: "centre" },
    { id: "lit-leaves", title: { en: "Leafy shoot ends of the skin in the light", de: "Belaubte Triebenden der Haut im Licht" }, materials: ["privet-leaf"], ids: ["lit-"], pivot: "centre" },
    { id: "heart", title: { en: "Dark sprays in the depth of the wall", de: "Dunkle Zweige in der Tiefe der Wand" }, materials: ["privet-leaf"], ids: ["heart-"], pivot: "centre" },
    { id: "far-wall", title: { en: "The wall as one body at 1:500", de: "Die Wand als ein Körper in 1:500" }, materials: ["privet-leaf"], ids: ["hedge"], strokes: ["hedge"], pivot: "centre" },
    { id: "wood", title: { en: "Stems", de: "Stämmchen" }, materials: ["privet-bark"], regions: ["stem-bark"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "winter-thin", { "leaf-texture": look([0.42, 0.3, 0.22], 1, ["privet-leaf-autumn", "privet-leaf-winter"]), "lit-leaves": look([0.4, 0.28, 0.2], 1, ["privet-leaf-winter", "privet-leaf-bronze"]), heart: look(0.1, 1, "privet-leaf-winter"), wall: look(1, 1, ["privet-leaf-autumn", "privet-wall-thin", "privet-wall-thin"]), "far-wall": look(1, 1, ["privet-leaf-autumn", "privet-wall-thin", "privet-wall-thin"]), wood }, { twigwork: look(1), "winter-leaves": look([0, 0, 0], 1, ["privet-leaf-winter", "privet-leaf-bronze", "privet-leaf-winter"]), "winter-berries": look([1, 0.4]), litter: look([1, 0.5]) }, { en: "The wall is thin and pale: its clipped twigwork shows in the faces, with olive to bronze leaves at part of the twig ends and a few shrivelled black berries.", de: "Die Wand ist licht und fahl: ihr geschnittenes Zweigwerk zeigt sich in den Flächen, mit oliv bis bronzenen Blättern an einem Teil der Zweigenden und einzelnen schrumpeligen schwarzen Beeren." }),
    stage(plant, "leafing-out", { "leaf-texture": look([0.5, 0.8, 1, 1], [0.6, 0.65, 0.8, 1], ["privet-leaf-young", "privet-leaf-young", "privet-leaf-fresh"]), "lit-leaves": look([0.4, 0.9, 1, 1], [0.6, 0.62, 0.8, 1], "privet-leaf-young"), heart: look([0.1, 0.3, 0.7, 1], [0.65, 0.7, 0.8, 1], ["privet-leaf-young", "privet-leaf"]), wall: look(1, 1, ["privet-wall-thin", "privet-wall-thin", "privet-wall-flush", "privet-leaf-young"]), "far-wall": look(1, 1, ["privet-wall-thin", "privet-wall-flush", "privet-leaf-young"]), wood }, { twigwork: look(1), "winter-leaves": look([0.4, 0.2, 0]), "young-leaves": look([0.35, 1, 1], [0.45, 1, 1]), "winter-berries": look([0.4, 0]), litter: look([0.5, 0]) }, { en: "Light green young leaves break at all twig ends; the wall greens behind them and closes over the twigwork again.", de: "Hellgrüne junge Blätter treiben an allen Zweigenden aus; die Wand ergrünt dahinter und schliesst sich wieder über dem Zweigwerk." }),
    stage(plant, "full-leaf", { "leaf-texture": look(1, 1, ["privet-leaf-fresh", "privet-leaf"]), "lit-leaves": look(1, 1, ["privet-leaf-young", "privet-leaf-lit"]), heart: look(1, 1, ["privet-leaf", "privet-leaf-deep"]), wall: look(1, 1, ["privet-leaf-young", "privet-leaf", "privet-leaf"]), "far-wall": look(1, 1, ["privet-leaf-young", "privet-leaf", "privet-leaf"]), wood }, { twigwork: look(1), "young-leaves": look([1, 0.4, 0, 0, 0], 1, ["privet-leaf-young", "privet-leaf"]) }, { en: "The authored hedge: a closed wall that darkens from fresh to deep green.", de: "Die gezeichnete Hecke: eine geschlossene Wand, die von frischem zu tiefem Grün nachdunkelt." }),
    stage(plant, "flowering", { "leaf-texture": look(1), "lit-leaves": look(1, 1, "privet-leaf-lit"), heart: look(1, 1, "privet-leaf-deep"), wall: look(1), "far-wall": look(1), wood }, { twigwork: look(1), panicles: look([0.3, 1], 1, ["privet-bud", "privet-flower"]) }, { en: "Creamy panicles stand out of the clipped top, a few on the faces.", de: "Cremeweiße Rispen stehen aus der geschnittenen Oberseite, wenige an den Flächen." }),
    stage(plant, "fruit-green", { "leaf-texture": look(1), "lit-leaves": look(1, 1, "privet-leaf-lit"), heart: look(1, 1, "privet-leaf-deep"), wall: look(1), "far-wall": look(1), wood }, { twigwork: look(1), panicles: look([1, 0], [1, 0.8], ["privet-flower", "privet-flower-spent"]), berries: look([0.3, 1], [0.5, 1], "privet-berry-green") }, { en: "The panicles fade to buff; green berries set in their place.", de: "Die Rispen verblassen fahl; an ihrer Stelle setzen grüne Beeren an." }),
    stage(plant, "fruit-ripe", { "leaf-texture": look(1), "lit-leaves": look(1, 1, "privet-leaf-lit"), heart: look(1, 1, "privet-leaf-deep"), wall: look(1), "far-wall": look(1), wood }, { twigwork: look(1), berries: look(1, 1, ["privet-berry-green", "privet-berry", "privet-berry"]) }, { en: "The berries turn glossy black above the dark leaves.", de: "Die Beeren werden glänzend schwarz über dem dunklen Laub." }),
    stage(plant, "leaf-thinning", { "leaf-texture": look([1, 0.95, 0.75, 0.42], 1, ["privet-leaf", "privet-leaf-autumn", "privet-leaf-autumn"]), "lit-leaves": look([1, 0.9, 0.65, 0.4], 1, ["privet-leaf-lit", "privet-leaf-autumn", "privet-leaf-winter"]), heart: look([1, 0.7, 0.3, 0.1], 1, ["privet-leaf-deep", "privet-leaf-winter"]), wall: look(1, 1, ["privet-leaf", "privet-leaf-autumn", "privet-leaf-autumn"]), "far-wall": look(1, 1, ["privet-leaf", "privet-leaf-autumn", "privet-leaf-autumn"]), wood }, { berries: look([1, 1, 1, 1, 0.8, 0.5, 0, 0, 0], 1, ["privet-berry", "privet-berry-shrivelled"]), "yellow-leaves": look([0, 0.4, 0.8, 1, 0.8, 0.4, 0, 0, 0]), "bronze-leaves": look([0, 0.2, 0.5, 0.8, 1, 0.5, 0, 0, 0]), twigwork: look(1), "winter-leaves": look([0, 0, 0, 0, 0, 0, 0.3, 0.6, 0.85], 1, ["privet-leaf-autumn", "privet-leaf-winter"]), "winter-berries": look([0, 0, 0, 0, 0, 0, 0.5, 1, 1]), litter: look([0, 1]) }, { en: "The wall dulls; drifts of leaves turn yellow or bronze-purple and begin to fall, the first twigs show in the faces, the black berries persist.", de: "Die Wand wird stumpf; Züge von Blättern färben sich gelb oder bronzeviolett und beginnen zu fallen, die ersten Zweige zeigen sich in den Flächen, die schwarzen Beeren bleiben." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow-top"], notes: { en: "Snow lies as a slab on the clipped top.", de: "Schnee liegt als Platte auf der geschnittenen Oberseite." } },
    drought: { tissues: { "lit-leaves": { share: 0.85, size: 1, material: "privet-leaf-dry" }, "leaf-texture": { share: 1, size: 1, material: "privet-leaf-dry" }, wall: { share: 1, size: 1, material: "privet-leaf-dry" }, "far-wall": { share: 1, size: 1, material: "privet-leaf-dry" } }, parts: ["yellow-leaves", "litter"], notes: { en: "The leaves dull and yellow, a part is shed early.", de: "Das Laub wird stumpf und gelblich, ein Teil fällt vorzeitig." } },
  },
  swatches: keepSwatches("privet-hedge", {
    goofy: { "privet-leaf-lit": "grass", "privet-leaf-fresh": "grass", "privet-leaf-deep": "shade", "privet-wall-thin": "shade", "privet-wall-flush": "grass", "privet-twig": "shade", "privet-leaf-winter": "shade", "privet-leaf-young": "sunflower", "privet-leaf-autumn": "grass", "privet-leaf-yellow": "sunflower", "privet-leaf-bronze": "cherry", "privet-leaf-dry": "sunflower", "privet-bud": "cream", "privet-flower": "cream", "privet-flower-spent": "shade", "privet-berry-green": "grass", "privet-berry": "ink", "privet-berry-shrivelled": "ink", "privet-litter": "sunflower", "privet-snow": "cream" },
    aquarell: { "privet-leaf-lit": "sap-green-pale", "privet-leaf-fresh": "sap-green-pale", "privet-leaf-deep": "sap-green", "privet-wall-thin": "neutral-tint-pale", "privet-wall-flush": "sap-green-pale", "privet-twig": "sepia", "privet-leaf-winter": "neutral-tint", "privet-leaf-young": "sap-green-pale", "privet-leaf-autumn": "sap-green", "privet-leaf-yellow": "yellow-ochre-pale", "privet-leaf-bronze": "alizarin", "privet-leaf-dry": "yellow-ochre", "privet-bud": "sap-green-pale", "privet-flower": "paper", "privet-flower-spent": "yellow-ochre", "privet-berry-green": "sap-green-pale", "privet-berry": "sepia", "privet-berry-shrivelled": "sepia", "privet-litter": "yellow-ochre", "privet-snow": "paper" },
    manga: { "privet-leaf-lit": "white", "privet-leaf-fresh": "tone-light", "privet-leaf-deep": "black", "privet-wall-thin": "tone-light", "privet-wall-flush": "tone-light", "privet-twig": "black", "privet-leaf-winter": "tone-dark", "privet-leaf-young": "white", "privet-leaf-autumn": "tone-dark", "privet-leaf-yellow": "white", "privet-leaf-bronze": "black", "privet-leaf-dry": "tone-light", "privet-bud": "tone-light", "privet-flower": "white", "privet-flower-spent": "tone-light", "privet-berry-green": "tone-light", "privet-berry": "black", "privet-berry-shrivelled": "black", "privet-litter": "tone-light", "privet-snow": "white" },
    futuristic: { "privet-leaf-lit": "holo", "privet-leaf-fresh": "cyan", "privet-leaf-deep": "visor", "privet-wall-thin": "hull-lift", "privet-wall-flush": "holo", "privet-twig": "hull", "privet-leaf-winter": "hull-lift", "privet-leaf-young": "cyan", "privet-leaf-autumn": "visor", "privet-leaf-yellow": "glow", "privet-leaf-bronze": "magenta", "privet-leaf-dry": "hull-lift", "privet-bud": "holo", "privet-flower": "glow", "privet-flower-spent": "hull-lift", "privet-berry-green": "cyan", "privet-berry": "hull-deep", "privet-berry-shrivelled": "hull-deep", "privet-litter": "hull-lift", "privet-snow": "glow" },
    retro: { "privet-leaf-lit": "teal-flat", "privet-leaf-fresh": "mustard-flat", "privet-leaf-deep": "teal", "privet-wall-thin": "mustard", "privet-wall-flush": "teal-flat", "privet-twig": "brown-black", "privet-leaf-winter": "burnt-orange", "privet-leaf-young": "mustard-flat", "privet-leaf-autumn": "teal", "privet-leaf-yellow": "mustard-flat", "privet-leaf-bronze": "burnt-orange-flat", "privet-leaf-dry": "mustard", "privet-bud": "mustard", "privet-flower": "cream", "privet-flower-spent": "mustard", "privet-berry-green": "mustard", "privet-berry": "brown-black", "privet-berry-shrivelled": "brown-black", "privet-litter": "mustard", "privet-snow": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
