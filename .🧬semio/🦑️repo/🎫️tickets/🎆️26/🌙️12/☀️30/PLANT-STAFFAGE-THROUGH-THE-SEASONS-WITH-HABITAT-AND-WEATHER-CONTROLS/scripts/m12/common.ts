/** 🧺️ What the four Mediterranean plants of modeller m12 share on top of the season kit: places on the surface of a cushion of crown masses, ids in the order the season transform ranks them, and the pivot the transform resizes a solid about.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { hashOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧫️tissue/🟦️.ts";
import { measureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧊️solids/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { detached } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧲️attachment/🟦️.ts";
import { add, blob, cross, depthIn, dot, exit, exposure, GOLDEN, mix, mul, rnd, square, stepped, sub, turn, unit, world, type Mass, type Plant, type Vec } from "../kit/🟦️.ts";

/** 🖨️ The smallest printable feature of a scale in metres as the season check measures it (0.2 mm on paper). */
export const printable = (scale: number): number => (0.2 * scale) / 1000;

/** 🎯️ Where the ray from `origin` along the unit `d` leaves a group of crown masses: the outermost point and the mass it lies on; `undefined` when it meets none. */
export function surface(masses: readonly Mass[], origin: Vec, d: Vec): { readonly p: Vec; readonly mass: Mass; readonly t: number } | undefined {
  let best: { p: Vec; mass: Mass; t: number } | undefined;
  for (const mass of masses) {
    const t = exit(mass, origin, d);
    if (t > 0 && (best === undefined || t > best.t)) best = { p: add(origin, mul(d, t)), mass, t };
  }
  return best;
}

/** 🔢️ `count` ids `prefix-001…` in the order the season transform ranks them: a share `s` of a part shows the first `s · count` of them, so geometry laid out along this order appears and disappears in a chosen sequence, and two parts of the same count stay in step. */
export function ranked(prefix: string, count: number): Slug[] {
  return Array.from({ length: count }, (_, i) => `${prefix}-${String(i + 1).padStart(3, "0")}`).map((id) => [hashOf(id), id] as const).sort((a, b) => a[0] - b[0] || (a[1] < b[1] ? -1 : 1)).map(([, id]) => id);
}

/** 🏷️ Solids renamed so that the k-th of them is the k-th to appear as the share of their part grows. */
export const inOrder = <S extends VolumeSolid>(prefix: string, solids: readonly S[]): S[] => {
  const ids = ranked(prefix, solids.length);
  return solids.map((solid, k) => ({ ...solid, id: ids[k]! }));
};

/** 📌️ The world point the season transform resizes a solid about with the pivot `base`: its point nearest the axis of its bone. */
export const baseOf = (plant: Plant, solid: VolumeSolid): Vec => world(plant.frames[solid.bone]!, measureOf(solid, qualityOf(plant.asset)).base as unknown as Vec);
/** 🎯️ The world centroid the season transform resizes a solid about with the pivot `centre`. */
export const centreOf = (plant: Plant, solid: VolumeSolid): Vec => world(plant.frames[solid.bone]!, measureOf(solid, qualityOf(plant.asset)).centre as unknown as Vec);

/** 🎭️ The swatches of the five style renditions for seasonal materials, from one row per material: [aquarell, futuristic, goofy, manga, retro]. */
export const swatchTable = (rows: Readonly<Record<Slug, readonly [Slug, Slug, Slug, Slug, Slug]>>) => Object.fromEntries((["aquarell", "futuristic", "goofy", "manga", "retro"] as const).map((style, i) => [style, Object.fromEntries(Object.entries(rows).map(([material, row]) => [material, row[i]!]))]));

/** 🧴️ A place on the skin of a group of crown masses: the point, the direction out of the group there and the mass it lies on. */
export type Spot = { readonly key: string; readonly p: Vec; readonly out: Vec; readonly mass: Mass; readonly t: number };

/** 🧴️ `count` places on the skin of the masses `own` about the axis from `foot` to `top`: one per step of the golden angle, between the shares `from` and `to` of the axis, looking out square to it and lifted by `lift`; a place buried in one of the `other` masses is left out. */
export function skin(key: string, own: readonly Mass[], other: readonly Mass[], foot: Vec, top: Vec, count: number, spec: { readonly from: number; readonly to: number; readonly lift?: number }): Spot[] {
  const axis = unit(sub(top, foot));
  const e1 = square(axis, [1, 0, 0]);
  const e2 = cross(axis, e1);
  const spots: Spot[] = [];
  for (let i = 0; i < count; i++) {
    const t = spec.from + (spec.to - spec.from) * ((i + rnd(`${key}/${i}/t`)) / count);
    const turnAt = i * GOLDEN + rnd(`${key}/phase`) * 6.283;
    const d = unit(add(add(mul(e1, Math.cos(turnAt)), mul(e2, Math.sin(turnAt))), mul(axis, spec.lift ?? 0)));
    const origin = mix(foot, top, t);
    const hit = surface(own, origin, d);
    if (hit === undefined || other.some((m) => depthIn(m, hit.p) < 0.97)) continue;
    spots.push({ key: `${key}/${i}`, p: hit.p, out: d, mass: hit.mass, t });
  }
  return spots;
}

/** 🕸️ A polyhedron of the plant as triangles in the world rest frame. */
export type Hull = { readonly id: Slug; readonly bone: Slug; readonly triangles: readonly (readonly [Vec, Vec, Vec])[]; readonly lo: Vec; readonly hi: Vec };

/** 🕸️ The polyhedra among the solids of a scale as {@link Hull}s (`pick` chooses them). */
export function hulls(plant: Plant, scale: 50 | 100 | 200 | 500, pick: (solid: VolumeSolid) => boolean): Hull[] {
  const volume = plant.asset.volumes[`${scale}`];
  const out: Hull[] = [];
  for (const solid of volume.status === "authored" ? volume.body : []) {
    if (solid.kind !== "polyhedron" || !pick(solid)) continue;
    const frame = plant.frames[solid.bone]!;
    const { translation = [0, 0, 0], rotation, scale: s = [1, 1, 1] } = solid.transform ?? {};
    const points = solid.vertices.map((v) => {
      const scaled: Vec = [v[0] * s[0]!, v[1] * s[1]!, v[2] * s[2]!];
      let turned = scaled;
      if (rotation !== undefined) {
        const u: Vec = [rotation[0], rotation[1], rotation[2]];
        const t = mul(cross(u, scaled), 2);
        turned = add(add(scaled, mul(t, rotation[3])), cross(u, t));
      }
      return world(frame, add(turned, translation as unknown as Vec));
    });
    const lo = [0, 1, 2].map((d) => Math.min(...points.map((p) => p[d]!))) as unknown as Vec;
    const hi = [0, 1, 2].map((d) => Math.max(...points.map((p) => p[d]!))) as unknown as Vec;
    out.push({ id: solid.id, bone: solid.bone, triangles: solid.triangles.map((t) => [points[t[0]]!, points[t[1]]!, points[t[2]]!] as const), lo, hi });
  }
  return out;
}

/** 🏹️ The farthest point at which the ray from `origin` along the unit `d` meets any of the hulls (Möller and Trumbore): the place on the outside of the crown that looks along `d`. */
export function pierce(all: readonly Hull[], origin: Vec, d: Vec): { readonly p: Vec; readonly hull: Hull; readonly t: number } | undefined {
  let best: { p: Vec; hull: Hull; t: number } | undefined;
  for (const hull of all) {
    let reach = 0;
    for (let k = 0; k < 3; k++) reach = Math.max(reach, Math.abs(hull.lo[k]! - origin[k]!), Math.abs(hull.hi[k]! - origin[k]!));
    if (best !== undefined && reach * 1.75 < best.t) continue;
    for (const [a, b, c] of hull.triangles) {
      const [e1, e2] = [sub(b, a), sub(c, a)];
      const h = cross(d, e2);
      const det = dot(e1, h);
      if (Math.abs(det) < 1e-12) continue;
      const s = sub(origin, a);
      const u = dot(s, h) / det;
      if (u < 0 || u > 1) continue;
      const q = cross(s, e1);
      const v = dot(d, q) / det;
      if (v < 0 || u + v > 1) continue;
      const t = dot(e2, q) / det;
      if (t > 1e-6 && (best === undefined || t > best.t)) best = { p: add(origin, mul(d, t)), hull, t };
    }
  }
  return best;
}

/** 🌐️ `count` unit directions spread evenly over the sphere (golden spiral), turned by a phase from `key`. */
export function sphere(key: string, count: number): Vec[] {
  const phase = rnd(`${key}/phase`) * 6.283;
  return Array.from({ length: count }, (_, i) => {
    const y = 1 - (2 * (i + 0.5)) / count;
    const r = Math.sqrt(1 - y * y);
    return [r * Math.cos(i * GOLDEN + phase), y, r * Math.sin(i * GOLDEN + phase)] as Vec;
  });
}

/** 🧷️ A kit place from a point on the outside of a crown: the organ leaves along `out`; `axis` lies in the surface. */
export const siteAt = (plant: Plant, key: string, p: Vec, out: Vec, bone: Slug) => ({ key, p, axis: square(out, [0, 1, 0]), out, r: 0, bone, order: 1, exposure: exposure(plant, p) });

/** 🧲️ The solids of one part that the season check accepts as hanging on the plant at a scale: those that reach the authored body directly or through another solid of the same part. The others are left out (the check tests every part alone against the plant, so an organ carried only by a solid of another part does not count). */
export function hanging<S extends VolumeSolid>(plant: Plant, scale: 50 | 100 | 200 | 500, solids: readonly S[]): S[] {
  const volume = plant.asset.volumes[`${scale}`];
  const loose = new Set(detached(plant.asset, volume.status === "authored" ? volume.body : [], solids, printable(scale)));
  return solids.filter((solid) => !loose.has(solid.id));
}

/** 🍂️ Things lying on the ground under a crown: `rings` loose circles of flat ellipsoids of `lengthM` by `widthM`, each circle through a point at the foot of the stem (`footM` from the axis) where one of them lies against the plant, so that every circle hangs on it; the circles run out to `reachM` in all directions and are densest near the stem. One solid a circle, role `ground`. */
export function scatter(plant: Plant, spec: { readonly material: Slug; readonly tone: number; readonly prefix: string; readonly rings: number; readonly lengthM: number; readonly widthM: number; readonly thicknessM: number; readonly footM: number; readonly reachM: number; readonly everyM: number }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  const frame = plant.frames[bone]!;
  return Array.from({ length: spec.rings }, (_, i) => {
    const key = `${spec.prefix}/${i}`;
    const turnAt = (i + rnd(`${key}/a`)) * (6.283 / spec.rings) * 2.4;
    const radial: Vec = [Math.cos(turnAt), 0, Math.sin(turnAt)];
    const anchor = add(mul(radial, spec.footM), [0, spec.thicknessM / 2, 0]);
    const u = turn(radial, [0, 1, 0], (rnd(`${key}/u`) * 2 - 1) * 1.1);
    const radius = (spec.reachM - spec.footM) * (0.12 + 0.38 * Math.sqrt((i + rnd(`${key}/r`)) / spec.rings));
    const count = Math.max(3, Math.min(200, Math.round(((6.283 * radius) / spec.everyM) * (0.6 + 0.8 * rnd(`${key}/n`)))));
    const lay = turn(radial, [0, 1, 0], rnd(`${key}/lay`) * 6.283);
    return { ...blob(plant, bone, anchor, lay, cross(lay, [0, 1, 0]), [spec.lengthM / 2, spec.widthM / 2, spec.thicknessM / 2], { material: spec.material, tone: spec.tone, prefix: spec.prefix, role: "ground" }, i + 1), repeat: stepped(frame, count, add(anchor, mul(u, radius)), [0, 1, 0], 6.283 / count + 0.25 * (rnd(`${key}/step`) * 2 - 1)) };
  });
}
