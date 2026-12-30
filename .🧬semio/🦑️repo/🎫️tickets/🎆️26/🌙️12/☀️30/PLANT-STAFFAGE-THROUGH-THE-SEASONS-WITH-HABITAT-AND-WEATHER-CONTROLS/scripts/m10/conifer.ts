/** 🌲️ Evergreen conifers for the season kit: places on the true skin of the crown masses (their meshes, not their boxes), and the organs a conifer carries there: candles, cones, pollen clusters, shoot tips, needle carpets and snow.
 *
 * A conifer keeps its crown all year, so nothing is grown from bare wood; every organ stands on the surface of a foliage solid, its foot sunk into it. Places come from rays cast from the middle of a solid in directions hashed from its id, so the n-th place of a solid is the same at every scale that keeps the solid.
 *
 * @see ../kit/🟦️.ts — the kit this builds on
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { copyMesh, repeatMaps } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { DOWN, GOLDEN, UP, add, axisSolid, blob, cross, dot, exposure, len, stepped, mul, rnd, square, sub, sway, turn, unit, type Dress, type Plant, type Scale, type Site, type Vec } from "../kit/🟦️.ts";

/** 🔬️ The smallest printable feature of a scale in metres: 0.2 mm on paper, the default print profile the validator measures with. */
export const featureOf = (scale: Scale): number => (0.2 * scale) / 1000;

type Triangle = readonly [Vec, Vec, Vec];
type Skin = { readonly solid: VolumeSolid; readonly triangles: readonly Triangle[]; readonly coarse: readonly Triangle[]; readonly lo: readonly number[]; readonly hi: readonly number[]; readonly middle: Vec; readonly area: number };

/** 📍️ A place on the skin of a crown mass: a {@link Site} whose `axis` and `out` are the outward normal, with the solid it lies on, its material and how far the coarser mesh of the validator lies below it (`deepM`, 0 on a polyhedron). */
export type Spot = Site & { readonly normal: Vec; readonly solid: Slug; readonly material: Slug; readonly n: number; readonly deepM: number };

/** 🧱️ The meshes of the copies of a solid in the world at rest. */
function meshesOf(plant: Plant, solid: VolumeSolid, quality: Parameters<typeof copyMesh>[1] = qualityOf(plant.asset)): { readonly triangles: Triangle[]; readonly lo: number[]; readonly hi: number[] }[] {
  const { o, u, v, w } = plant.frames[solid.bone]!;
  const { positions, indices } = copyMesh(solid, quality);
  const copies = solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat);
  return copies.map(({ a, b }) => {
    const points: Vec[] = [];
    for (let i = 0; i < positions.length; i += 3) {
      const own = [0, 1, 2].map((d) => a[3 * d]! * positions[i]! + a[3 * d + 1]! * positions[i + 1]! + a[3 * d + 2]! * positions[i + 2]! + b[d]!);
      points.push([0, 1, 2].map((d) => o[d]! + u[d]! * own[0]! + v[d]! * own[1]! + w[d]! * own[2]!) as unknown as Vec);
    }
    const triangles: Triangle[] = [];
    for (let t = 0; t < indices.length; t += 3) triangles.push([points[indices[t]!]!, points[indices[t + 1]!]!, points[indices[t + 2]!]!]);
    return { triangles, lo: [0, 1, 2].map((d) => Math.min(...points.map((p) => p[d]!))), hi: [0, 1, 2].map((d) => Math.max(...points.map((p) => p[d]!))) };
  });
}

/** 🪨️ The tessellation the attachment rule of the validator measures with: coarser than the drawn mesh, so a round solid lies up to a chord height inside its drawn skin. */
const COARSE = { chordM: 0.02, minSegments: 8, maxSegments: 12 } as const;

const SKINS = new WeakMap<Plant, Map<Scale, Skin[]>>();

/** 🧥️ The meshes of the foliage solids of a scale in the world at rest. */
export function skins(plant: Plant, scale: Scale): readonly Skin[] {
  let by = SKINS.get(plant);
  if (by === undefined) SKINS.set(plant, (by = new Map()));
  let made = by.get(scale);
  if (made === undefined) {
    const volume = plant.asset.volumes[`${scale}`];
    const foliage = new Set(plant.levels[scale].masses.map((m) => m.id));
    made = (volume.status === "authored" ? volume.body : []).filter((solid) => foliage.has(solid.id)).flatMap((solid) => meshesOf(plant, solid).map((mesh, copy) => {
      const triangles = mesh.triangles;
      const coarse = solid.kind === "polyhedron" ? triangles : meshesOf(plant, solid, COARSE)[copy]!.triangles;
      const middle: Vec = [(mesh.lo[0]! + mesh.hi[0]!) / 2, (mesh.lo[1]! + mesh.hi[1]!) / 2, (mesh.lo[2]! + mesh.hi[2]!) / 2];
      return { solid, triangles, coarse, lo: mesh.lo, hi: mesh.hi, middle, area: triangles.reduce((sum, [a, b, c]) => sum + len(cross(sub(b, a), sub(c, a))) / 2, 0) };
    }));
    by.set(scale, made);
  }
  return made;
}

/** 🎯️ The farthest point where the ray from `o` along the unit `d` leaves a mesh, with the outward normal there (Möller–Trumbore). */
function leaves(triangles: readonly Triangle[], o: Vec, d: Vec): { readonly t: number; readonly normal: Vec } | undefined {
  let best: { t: number; normal: Vec } | undefined;
  for (const [a, b, c] of triangles) {
    const [e1, e2] = [sub(b, a), sub(c, a)];
    const h = cross(d, e2);
    const det = dot(e1, h);
    if (Math.abs(det) < 1e-12) continue;
    const s = sub(o, a);
    const u = dot(s, h) / det;
    if (u < 0 || u > 1) continue;
    const q = cross(s, e1);
    const v = dot(d, q) / det;
    if (v < 0 || u + v > 1) continue;
    const t = dot(e2, q) / det;
    if (t > 1e-6 && (best === undefined || t > best.t)) { const n = unit(cross(e1, e2)); best = { t, normal: dot(n, d) < 0 ? mul(n, -1) : n }; }
  }
  return best;
}

/** 🫥️ Whether a point lies inside a mesh (ray parity). */
function inside(skin: Skin, p: Vec): boolean {
  if ([0, 1, 2].some((k) => p[k]! < skin.lo[k]! || p[k]! > skin.hi[k]!)) return false;
  const d = unit([1, 0.0137, 0.0071]);
  let hits = 0;
  for (const [a, b, c] of skin.triangles) {
    const [e1, e2] = [sub(b, a), sub(c, a)];
    const h = cross(d, e2);
    const det = dot(e1, h);
    if (Math.abs(det) < 1e-12) continue;
    const s = sub(p, a);
    const u = dot(s, h) / det;
    if (u < 0 || u > 1) continue;
    const q = cross(s, e1);
    const v = dot(d, q) / det;
    if (v < 0 || u + v > 1) continue;
    if (dot(e2, q) / det > 0) hits++;
  }
  return hits % 2 === 1;
}

/** 🌐️ Places on the skin of the crown: `perM2` rays per square metre of every foliage solid (at most `most` a solid), kept where `keep` agrees and where the place is not buried in a neighbouring solid (`clearM` out along the normal is free) nor on a knife edge of its own solid (`thickM` in along the normal is inside), and where the drawn skin of a round solid lies at most `flushM` outside the coarser mesh the validator hangs parts on. `openM` keeps only places that look into the open: nothing of the crown within that distance along the normal. `seed` separates the organs: two seeds give two sets of places. */
export function spots(plant: Plant, scale: Scale, spec: { readonly seed: string; readonly perM2: number; readonly most?: number; readonly least?: number; readonly clearM?: number; readonly thickM?: number; readonly flushM?: number; readonly openM?: number; readonly keep?: (spot: Spot) => boolean; readonly pick?: (solid: VolumeSolid) => boolean }): Spot[] {
  const all = skins(plant, scale);
  const out: Spot[] = [];
  for (const skin of all) {
    if (spec.pick !== undefined && !spec.pick(skin.solid)) continue;
    const count = Math.min(spec.most ?? 400, Math.max(spec.least ?? 0, Math.round(skin.area * spec.perM2)));
    for (let i = 0; i < count; i++) {
      const key = `${spec.seed}/${skin.solid.id}/${i}`;
      const [z, phi] = [sway(`${key}/z`), rnd(`${key}/phi`) * 2 * Math.PI];
      const d: Vec = [Math.sqrt(1 - z * z) * Math.cos(phi), z, Math.sqrt(1 - z * z) * Math.sin(phi)];
      const hit = leaves(skin.triangles, skin.middle, d);
      if (hit === undefined) continue;
      const deepM = skin.coarse === skin.triangles ? 0 : Math.max(0, hit.t - (leaves(skin.coarse, skin.middle, d)?.t ?? 0));
      if (deepM > (spec.flushM ?? 0.004)) continue;
      const p = add(skin.middle, mul(d, hit.t));
      if (!inside(skin, sub(p, mul(hit.normal, spec.thickM ?? 0.03)))) continue;
      const free = add(p, mul(hit.normal, spec.clearM ?? 0.06));
      if (all.some((other) => other !== skin && inside(other, free))) continue;
      if (spec.openM !== undefined && [0.2, 0.45, 0.7, 1].some((t) => { const q = add(p, mul(hit.normal, spec.openM! * t)); return all.some((other) => inside(other, q)); })) continue;
      const spot: Spot = { key, p, axis: hit.normal, out: hit.normal, r: 0, bone: skin.solid.bone, order: 1, exposure: exposure(plant, p), normal: hit.normal, solid: skin.solid.id, material: skin.solid.material, n: i, deepM };
      if (spec.keep === undefined || spec.keep(spot)) out.push(spot);
    }
  }
  return out;
}

/** 🧭️ A spot whose organ points along `dir` instead of the normal, its foot sunk `sinkM` into the mass. */
export const aimed = (spot: Spot, dir: Vec, sinkM = 0): Spot => ({ ...spot, p: sub(spot.p, mul(spot.normal, sinkM)), axis: unit(dir), out: unit(dir) });

/** ✂️ The first `count` spots in the order of a hash of their key: a nested, even choice. */
export const some = <T extends Site>(sites: readonly T[], count: number, seed = ""): T[] => [...sites].sort((a, b) => rnd(`${seed}/${a.key}/some`) - rnd(`${seed}/${b.key}/some`)).slice(0, Math.max(0, Math.round(count)));

/** 📏️ Spots thinned so that no two lie nearer than `gapM`, the earlier kept. */
export function apart<T extends Site>(sites: readonly T[], gapM: number): T[] {
  const kept: T[] = [];
  for (const site of sites) if (!kept.some((other) => len(sub(other.p, site.p)) < gapM)) kept.push(site);
  return kept;
}

/** 📐️ The direction and length of the shoot {@link shootsOn} stands on a place; its tip is `site.p + d · length`. */
export function shootOf(site: Spot, spec: { readonly lengthM: number; readonly vary?: number; readonly lean: number; readonly droop?: number }): { readonly d: Vec; readonly length: number } {
  return { d: unit(add(add(mul(UP, 1 - spec.lean), mul(site.normal, spec.lean)), add(mul(DOWN, spec.droop ?? 0), [sway(`${site.key}/lx`) * 0.14, 0, sway(`${site.key}/lz`) * 0.14]))), length: spec.lengthM * (1 + (spec.vary ?? 0.3) * sway(`${site.key}/length`)) };
}

/** 🕯️ Shoots standing on the skin: one tapering capsule a place from `sinkM` inside the mass, `lengthM` long (varied by `vary`), leaning from the plumb line towards the normal by `lean` (0 plumb, 1 along the normal) and bent `droop` towards the ground. `root` buries that share of the length again below the skin, so that the middle of the solid lies on the skin and a `size` about the centre lets it grow out of the mass. */
export function shootsOn(plant: Plant, scale: Scale, sites: readonly Spot[], spec: Dress & { readonly lengthM: number; readonly vary?: number; readonly r0M: number; readonly r1M: number; readonly lean: number; readonly droop?: number; readonly sinkM?: number; readonly root?: number; readonly slender?: boolean }): VolumeSolid[] {
  const least = featureOf(scale) / 2;
  return sites.map((site, i) => {
    const { d, length } = shootOf(site, spec);
    const foot = sub(sub(site.p, mul(site.normal, spec.sinkM ?? 0.03)), mul(d, length * (spec.root ?? 0)));
    const solid = axisSolid(plant, site.bone, [foot, add(site.p, mul(d, length))], [Math.max(spec.r0M, spec.slender ? 0 : least), Math.max(spec.r1M, spec.slender ? 0 : least)], spec, i + 1);
    return spec.slender ? { ...solid, slender: true } : solid;
  });
}

/** 🥚️ Ellipsoids on the skin: one a place, `lengthM` long along its direction (the normal turned towards `aim` by `lean`), `widthM` and `flatM` across, the centre `outM` of its half length outside the skin. With `outM` 0 the centre lies on the coarser mesh of the validator and the length is extended by as much, so that the cushion keeps hold of the plant at every size. `group` makes every solid a loose group: `count` copies about the normal by the golden angle on a ring of about `radiusM`, one organ that comes and goes together; with `scatter` the group is two solids of one organ, the smaller share of the copies on an inner ring, so that no ring shows. */
export function blobsOn(plant: Plant, scale: Scale, sites: readonly Spot[], spec: Dress & { readonly lengthM: number; readonly widthM: number; readonly flatM?: number; readonly aim?: Vec; readonly lean?: number; readonly outM?: number; readonly vary?: number; readonly group?: { readonly count: number; readonly radiusM: number; readonly scatter?: boolean } }): VolumeSolid[] {
  const least = featureOf(scale);
  return sites.flatMap((site, i) => {
    const d = unit(add(add(mul(site.normal, 1 - (spec.lean ?? 0)), mul(spec.aim ?? UP, spec.lean ?? 0)), [sway(`${site.key}/bx`) * 0.12, 0, sway(`${site.key}/bz`) * 0.12]));
    const k = 1 + (spec.vary ?? 0.25) * sway(`${site.key}/size`);
    const deep = spec.outM === 0 ? site.deepM * 1.15 : 0;
    const [l, w, f] = [Math.max(spec.lengthM * k, least) + 2 * deep, Math.max(spec.widthM * k, least), Math.max((spec.flatM ?? spec.widthM) * k, least * 0.8)];
    const ring = spec.group === undefined ? 0 : spec.group.radiusM * (0.55 + 0.75 * rnd(`${site.key}/ring`));
    const side = turn(square(site.normal, UP), site.normal, rnd(`${site.key}/side`) * 2 * Math.PI);
    const one = blob(plant, site.bone, add(add(sub(site.p, mul(d, deep)), mul(d, (l / 2) * (spec.outM ?? 0.6))), mul(side, ring)), d, square(d, site.normal), [l / 2, f / 2, w / 2], spec, i + 1);
    if (spec.group === undefined) return [one];
    if (!spec.group.scatter) return [{ ...one, repeat: stepped(plant.frames[site.bone]!, spec.group.count, site.p, site.normal, GOLDEN) }];
    const inner = Math.max(1, Math.round(spec.group.count * 0.4));
    const core = blob(plant, site.bone, add(add(sub(site.p, mul(d, deep)), mul(d, (l / 2) * (spec.outM ?? 0.6))), mul(turn(side, site.normal, 0.9 + 2 * rnd(`${site.key}/core`)), ring * (0.25 + 0.3 * rnd(`${site.key}/in`)))), d, square(d, site.normal), [l / 2, f / 2, w / 2], { ...spec, prefix: `${spec.prefix}core` }, i + 1);
    return [{ ...one, repeat: stepped(plant.frames[site.bone]!, spec.group.count - inner, site.p, site.normal, GOLDEN * (0.8 + 0.5 * rnd(`${site.key}/step`))) }, { ...core, repeat: stepped(plant.frames[site.bone]!, inner, site.p, site.normal, GOLDEN) }];
  });
}

/** 🌰️ Cones on the skin: one body of revolution a place along its `out`, `lengthM` by `widthM`, `barrel` 0 an egg widest below the middle to 1 a barrel with a flat top, with `ridges` rows of scales; the foot `sinkM` inside the mass. `size` scales the whole cone about its foot. */
export function conesOn(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly widthM: number; readonly barrel: number; readonly ridges?: number; readonly sinkM?: number; readonly size?: number; readonly vary?: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const q = (x: number): number => Math.round(x * 1e4) / 1e4;
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const k = (spec.size ?? 1) * (1 + (spec.vary ?? 0.18) * sway(`${site.key}/cone`));
    const [length, width] = [Math.max(spec.lengthM * k, feature * 1.2), Math.max(spec.widthM * k, feature)];
    const ridges = spec.ridges ?? 0;
    const steps = ridges === 0 ? 7 : ridges * 2;
    const profile = Array.from({ length: steps + 1 }, (_, j) => {
      const t = j / steps;
      const egg = Math.sin(Math.PI * Math.min(1, 0.06 + 0.94 * t) ** 0.8) ** 0.75;
      const tub = Math.min(1, 6 * t + 0.25) * Math.min(1, 5 * (1 - t) + 0.45) * (0.94 + 0.06 * Math.sin(Math.PI * t));
      const r = (width / 2) * (egg * (1 - spec.barrel) + tub * spec.barrel) * (ridges > 0 && j % 2 === 1 ? 1.1 : 1);
      return [q(length * t), q(j === 0 || j === steps ? 0 : Math.max(r, feature / 4))] as [number, number];
    });
    const foot = sub(site.p, mul(site.out, spec.sinkM ?? 0.01));
    const local = (v: Vec): [number, number, number] => [q(dot(v, frame.u)), q(dot(v, frame.v)), q(dot(v, frame.w))];
    return { id: `${spec.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: spec.material, role: spec.role ?? ("body" as const), tone: spec.tone, kind: "revolve" as const, profile, axis: local(site.out), origin: local(sub(foot, frame.o)) };
  });
}

/** 🍂️ A carpet of fallen needles: `patches` thin discs of the role `ground` under the crown out to `radiusM`, the first in the middle, the others around it by the golden angle, each of its own size and turn. */
export function carpet(plant: Plant, spec: Dress & { readonly radiusM: number; readonly patches: number; readonly thicknessM: number; readonly centre?: Vec }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  const centre: Vec = spec.centre ?? [plant.crown.centre[0], 0, plant.crown.centre[2]];
  const dress = { ...spec, role: "ground" as const };
  return Array.from({ length: spec.patches }, (_, i) => {
    const key = `${spec.prefix}/patch/${i}`;
    const ring = i === 0 ? 0 : spec.radiusM * (0.36 + 0.28 * rnd(`${key}/ring`));
    const r = i === 0 ? spec.radiusM * (spec.patches === 1 ? 1 : 0.5) : spec.radiusM * (0.24 + 0.14 * rnd(`${key}/r`));
    const yaw = i * 2.39996 + rnd(`${key}/yaw`);
    const lay: Vec = [Math.cos(yaw * 1.7), 0, Math.sin(yaw * 1.7)];
    return blob(plant, bone, add(centre, [Math.cos(yaw) * ring, spec.thicknessM / 2, Math.sin(yaw) * ring]), lay, cross(lay, UP), [r, r * (0.62 + 0.3 * rnd(`${key}/w`)), spec.thicknessM / 2], dress, i + 1);
  });
}

/** ❄️ Snow on the crown: on every foliage solid picked, drifts where its skin faces the sky (normal within `maxSlopeDeg` of plumb): flat ellipsoids `depthM` thick and about `patchM` wide lying in the skin, one every `everyM2` square metres of solid, at least `least` a solid. */
export function snowOn(plant: Plant, scale: Scale, spec: Dress & { readonly depthM: number; readonly patchM: number; readonly perM2: number; readonly maxSlopeDeg: number; readonly least?: number; readonly most?: number; readonly pick?: (solid: VolumeSolid) => boolean }): VolumeSolid[] {
  const flat = Math.cos((spec.maxSlopeDeg * Math.PI) / 180);
  const sites = apart(spots(plant, scale, { seed: `${spec.prefix}/snow`, perM2: spec.perM2 * 4, least: (spec.least ?? 1) * 6, most: spec.most ?? 60, clearM: spec.depthM, flushM: 0.03, keep: (s) => s.normal[1] >= flat, pick: spec.pick }), spec.patchM * 0.42);
  const depth = Math.max(spec.depthM, featureOf(scale));
  return sites.map((site, i) => {
    const k = 0.6 + 0.8 * rnd(`${site.key}/snow`);
    const along = turn(square(site.normal, [1, 0, 0]), site.normal, rnd(`${site.key}/turn`) * Math.PI);
    return blob(plant, site.bone, add(site.p, mul(site.normal, depth * 0.2)), along, site.normal, [(spec.patchM * k) / 2, depth / 2, (spec.patchM * k * (0.6 + 0.3 * rnd(`${site.key}/w`))) / 2], spec, i + 1);
  });
}

/** 🎨️ The colour `t` of the way from one sRGB hex colour to another. */
export function between(a: string, b: string, t: number): string {
  const part = (hex: string, i: number): number => parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16);
  return `#${[0, 1, 2].map((i) => Math.round(part(a, i) + (part(b, i) - part(a, i)) * t).toString(16).padStart(2, "0")).join("")}`;
}

/** 🖍️ What a seasonal material is to a style that paints with a few swatches. */
export type Hue = "green-light" | "green" | "brown" | "yellow" | "red" | "snow" | "straw" | "grey" | "cream";
const STYLE_SWATCHES: Readonly<Record<"aquarell" | "futuristic" | "goofy" | "manga" | "retro", Readonly<Record<Hue, Slug>>>> = {
  aquarell: { "green-light": "sap-green-pale", green: "sap-green", brown: "burnt-sienna", yellow: "yellow-ochre", red: "alizarin", snow: "paper", straw: "yellow-ochre-pale", grey: "neutral-tint-pale", cream: "yellow-ochre-pale" },
  futuristic: { "green-light": "holo", green: "visor", brown: "hull", yellow: "glow", red: "magenta", snow: "glow", straw: "hull-lift", grey: "hull-lift", cream: "glow" },
  goofy: { "green-light": "grass", green: "grass", brown: "shade", yellow: "sunflower", red: "cherry", snow: "cream", straw: "sunflower", grey: "shade", cream: "cream" },
  manga: { "green-light": "white", green: "tone-light", brown: "tone-dark", yellow: "white", red: "tone-dark", snow: "white", straw: "tone-light", grey: "tone-light", cream: "white" },
  retro: { "green-light": "mustard-flat", green: "teal-flat", brown: "burnt-orange-flat", yellow: "mustard-flat", red: "burnt-orange-flat", snow: "cream", straw: "mustard", grey: "cream", cream: "cream" },
};
/** 🎭️ The swatches of the five styles for seasonal materials given by their hue. */
export const swatchesFor = (hues: Readonly<Record<Slug, Hue>>) => Object.fromEntries(Object.entries(STYLE_SWATCHES).map(([style, table]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, table[hue]]))]));

/** 🗓️ The titles of the calendar stages of a plant, by stage id, from its habitat file. */
export function stageTitles(plant: Plant): Readonly<Record<Slug, { readonly en: string; readonly de: string }>> {
  const habitat = (JSON.parse(readFileSync(join(plant.folder, "🌱️habitat/🔣️.json"), "utf8")) as { habitat: { calendar: readonly { id: Slug; title: { en: string; de: string } }[] } }).habitat;
  return Object.fromEntries(habitat.calendar.map((stage) => [stage.id, stage.title]));
}
