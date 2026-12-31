/** 🏁️ Helpers of finisher f01 on top of the season kit: crown masses sorted into zones, so that leaves come, colour and fall zone by zone instead of all at once; opposite organs as one solid; drifts of fallen leaves that show in an elevation; places on the outside of the crown for what must be seen on it; the solids of the style renditions sorted into the tissues that name their solids; a twig into every crown mass that holds no wood; twigs rooted in the true mesh of the limb they leave.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Slug, Text, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Look, Tissue } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { spray } from "../r2/frond.ts";
import { add, blob, cross, depthIn, dot, exposure, extentAlong, GOLDEN, mul, rnd, SCALES, smooth, square, stepped, sub, sway, unit, UP, world, type Dress, type Mass, type Plant, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";

/** 🧅️ A zone of the crown: its id suffix, its title, and the share of the masses it takes (the shares of all zones sum to 1). */
export type Zone = { readonly id: Slug; readonly title: Text; readonly share: number };

/** 🗺️ The crown masses of one material as tissues, one per zone, the most exposed masses (outer and upper, see {@link exposure}) in the first zone; `jitter` (0..1) mixes chance into the rank so that zones interlock instead of forming shells. Every mass id of every scale is in exactly one tissue, named whole (`lobe-012$`). */
export function zoned(plant: Plant, base: { readonly id: Slug; readonly title: Text; readonly material: Slug; readonly region?: Slug; readonly pivot?: "centre" | "base"; readonly pick?: (mass: Mass) => boolean }, zones: readonly Zone[], jitter = 0.25): Tissue[] {
  const rank = new Map<Slug, number>();
  for (const scale of SCALES) for (const m of plant.levels[scale].masses) if (m.material === base.material && (base.pick?.(m) ?? true) && !rank.has(m.id)) rank.set(m.id, exposure(plant, m.centre) + jitter * (rnd(`${plant.id}/${m.id}/zone`) - 0.5));
  const sorted = [...rank.entries()].sort((a, b) => b[1] - a[1]).map(([id]) => id);
  let from = 0;
  return zones.map((zone, i) => {
    const to = i === zones.length - 1 ? sorted.length : Math.round(from + zone.share * sorted.length);
    const ids = sorted.slice(from, to).sort().map((id) => `${id}$`);
    from = to;
    return { id: `${base.id}-${zone.id}`, title: { en: `${base.title.en}, ${zone.title.en}`, de: `${base.title.de}, ${zone.title.de}` }, materials: [base.material], ids, ...(base.region === undefined ? {} : { regions: [base.region] }), pivot: base.pivot ?? "centre" };
  });
}

/** 👗️ One look per tissue from a function of the tissue id: every stage must list every tissue. */
export const looks = (tissues: readonly Tissue[], of: (id: Slug) => Look): Record<Slug, Look> => Object.fromEntries(tissues.map((t) => [t.id, of(t.id)]));

/** 👯️ An opposite pair of round organs at every place as one solid (flower tufts of ash, bud pairs): an ellipsoid of `lengthM` standing off the twig and `widthM` across, its foot sunk in the twig, repeated half a turn about the twig. A share of the part then keeps and drops whole pairs. */
export function pairs(plant: Plant, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly widthM: number }): VolumeSolid[] {
  return sites.map((site, i) => {
    const side = unit(sub(site.out, mul(site.axis, dot(site.out, site.axis))));
    const off = Math.hypot(side[0], side[1], side[2]) < 0.5 ? square(site.axis) : side;
    const length = spec.lengthM * (0.85 + 0.3 * rnd(`${site.key}/pair`));
    return { ...blob(plant, site.bone, add(site.p, mul(off, site.r + length * 0.38)), off, site.axis, [length / 2, spec.widthM / 2, spec.widthM / 2], spec, i + 1), repeat: stepped(plant.frames[site.bone]!, 2, site.p, site.axis, Math.PI) };
  });
}

/** 🍂️ Drifts of fallen leaves: `count` low mounds on the ground under the crown out to `radiusM`, each `sizeM` across (half to full) and `heightM` high, half sunk, with the ragged rim of blown leaves, so that the litter reads as a band in the elevations where flat leaves are seen edge-on. Role `ground`, on the root bone. */
export function drifts(plant: Plant, spec: Dress & { readonly radiusM: number; readonly count: number; readonly sizeM: number; readonly heightM: number }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  return Array.from({ length: spec.count }, (_, i) => {
    const key = `${plant.id}/${spec.prefix}/${i}`;
    const r = spec.radiusM * Math.sqrt((i + 0.2 + 0.6 * rnd(`${key}/r`)) / spec.count);
    const size = spec.sizeM * (0.5 + 0.5 * rnd(`${key}/size`));
    const yaw = rnd(`${key}/yaw`) * 6.283;
    const lens = blob(plant, bone, [plant.crown.centre[0] + r * Math.cos(i * GOLDEN), 0, plant.crown.centre[2] + r * Math.sin(i * GOLDEN)], [Math.cos(yaw), 0, Math.sin(yaw)], [-Math.sin(yaw), 0, Math.cos(yaw)], [size / 2, (size / 2) * (0.6 + 0.3 * rnd(`${key}/w`)), spec.heightM * (0.7 + 0.3 * rnd(`${key}/h`))], { ...spec, role: spec.role ?? "ground" }, i + 1) as unknown as { radii: Vec; sheet?: boolean };
    const { radii, sheet: flat, ...rest } = lens;
    void flat;
    const { points, triangles } = spray(key, 22, { spacingM: 1, hollow: 0.42, ragged: 0.5, blunt: 0 }, radii, (d) => [d[0] * Math.cos(yaw) + d[2] * Math.sin(yaw), -d[0] * Math.sin(yaw) + d[2] * Math.cos(yaw), d[1]]);
    return { ...rest, kind: "polyhedron", vertices: points.map((p) => p.map((x) => Math.round(x * 1e4) / 1e4)), triangles } as unknown as VolumeSolid;
  });
}

/** 🎯️ How far from `from` along the unit `d` a ray leaves the mesh of a polyhedron solid of the asset (the last crossing, Möller and Trumbore); `undefined` for another kind of solid or when the ray misses. */
function leaves(plant: Plant, solid: VolumeSolid, from: Vec, d: Vec): number | undefined {
  const s = solid as unknown as { kind: string; vertices?: Vec[]; triangles?: number[][]; transform?: { translation?: Vec; rotation?: readonly number[]; scale?: Vec } };
  if (s.kind !== "polyhedron" || s.vertices === undefined || s.triangles === undefined) return undefined;
  const frame = plant.frames[solid.bone]!;
  const q = s.transform?.rotation;
  const spun = (v: Vec): Vec => { if (q === undefined) return v; const u: Vec = [q[0]!, q[1]!, q[2]!]; const t = mul(cross(u, v), 2); return add(add(v, mul(t, q[3]!)), cross(u, t)); };
  const k = s.transform?.scale ?? [1, 1, 1];
  const points = s.vertices.map((v) => world(frame, add(spun([v[0] * k[0], v[1] * k[1], v[2] * k[2]]), s.transform?.translation ?? [0, 0, 0])));
  let far: number | undefined;
  for (const [i, j, l] of s.triangles) {
    const [a, e1, e2] = [points[i!]!, sub(points[j!]!, points[i!]!), sub(points[l!]!, points[i!]!)];
    const h = cross(d, e2);
    const det = dot(e1, h);
    if (Math.abs(det) < 1e-12) continue;
    const t0 = sub(from, a);
    const u = dot(t0, h) / det;
    const qv = cross(t0, e1);
    const v = dot(d, qv) / det;
    const t = dot(e2, qv) / det;
    if (u >= -1e-9 && v >= -1e-9 && u + v <= 1 + 1e-9 && t > 0 && (far === undefined || t > far)) far = t;
  }
  return far;
}

/** 🕯️ Places on the outside of the crown: for every crown mass that `pick` lets through, up to `each` points on its surface, seen from the crown axis outwards and upwards with some chance, that lie in no other mass; each sunk `sinkM` below the true surface of its mass (the mesh of a polyhedron, else the ellipsoid the kit reads) so that an organ standing there touches it. Organs on these places (candles, sprays on the face of the crown) are seen from wherever they face and are attached only while their mass is shown at full size. */
export function hullSites(plant: Plant, scale: Scale, spec: { readonly seed: string; readonly each: number; readonly sinkM: number; readonly lift?: number; readonly pick?: (mass: Mass) => boolean }): Site[] {
  const masses = plant.levels[scale].masses;
  const volume = plant.asset.volumes[`${scale}`];
  const solids = new Map((volume.status === "authored" ? volume.body : []).map((solid) => [solid.id, solid]));
  const sites: Site[] = [];
  for (const m of masses.filter(spec.pick ?? (() => true))) for (let k = 0; k < spec.each; k++) {
    const key = `${spec.seed}/${m.id}/${k}`;
    const radial = sub(m.centre, [plant.crown.centre[0], Math.min(m.centre[1], plant.crown.centre[1]) - 1, plant.crown.centre[2]]);
    const d = unit(add(add(unit(radial), [0, spec.lift ?? 0.35, 0]), [sway(`${key}/x`) * 0.7, sway(`${key}/y`) * 0.4, sway(`${key}/z`) * 0.7] as Vec));
    const reach = extentAlong(m, d);
    const p = add(m.centre, mul(d, reach * 0.98));
    if (masses.some((other) => other !== m && depthIn(other, p) < 1.02)) continue;
    const solid = solids.get(m.id);
    const surface = (solid === undefined ? undefined : leaves(plant, solid, m.centre, d)) ?? reach * 0.92;
    if (surface <= spec.sinkM * 1.5) continue;
    sites.push({ key, p: add(m.centre, mul(d, surface - spec.sinkM)), axis: d, out: d, r: 0, bone: m.bone, order: 0, exposure: exposure(plant, p) });
  }
  return sites;
}

const STYLES = ["aquarell", "futuristic", "goofy", "manga", "retro"] as const;

/** 📍️ Roughly where a solid lies in the world: the mean of what defines it, placed by its transform and its bone. */
function centreOf(plant: Plant, solid: VolumeSolid): Vec {
  const s = solid as unknown as { sections?: { at: Vec }[]; p0?: Vec; p1?: Vec; vertices?: Vec[]; origin?: Vec; transform?: { translation?: Vec; rotation?: readonly number[] } };
  const points = s.sections?.map((section) => section.at) ?? (s.p0 && s.p1 ? [s.p0, s.p1] : (s.vertices ?? (s.origin ? [s.origin] : [[0, 0, 0] as Vec])));
  const mean = mul(points.reduce((sum, q) => add(sum, q), [0, 0, 0] as Vec), 1 / points.length);
  const q = s.transform?.rotation;
  const turned = q === undefined ? mean : ((): Vec => { const u: Vec = [q[0]!, q[1]!, q[2]!]; const t = mul([u[1] * mean[2] - u[2] * mean[1], u[2] * mean[0] - u[0] * mean[2], u[0] * mean[1] - u[1] * mean[0]] as Vec, 2); return add(add(mean, mul(t, q[3]!)), [u[1] * t[2] - u[2] * t[1], u[2] * t[0] - u[0] * t[2], u[0] * t[1] - u[1] * t[0]] as Vec); })();
  return world(plant.frames[solid.bone] ?? plant.frames[plant.asset.rig.root]!, add(turned, s.transform?.translation ?? [0, 0, 0]));
}

/** 🎭️ The tissues with the solids of the style renditions sorted in. A style rendition has its own solids under its own ids, so a tissue that names the solids of the asset (`ids`) would leave the rendition's foliage standing in winter. For every material shared by the `named` tissues, the rendition solids of that material that none of them holds are ranked by exposure (outer and upper first) and dealt evenly to those tissues in the order of `named`, each by its whole id. Tissues outside `named` stay as they are. */
export function withStyles(plant: Plant, tissues: readonly Tissue[], named: readonly Slug[]): Tissue[] {
  const holds = (tissue: Tissue, id: string): boolean => tissue.ids === undefined || tissue.ids.some((entry) => (entry.endsWith("$") ? id === entry.slice(0, -1) : id.startsWith(entry)));
  const extra = new Map<Slug, string[]>(named.map((id) => [id, []]));
  const pool = named.flatMap((id) => tissues.filter((tissue) => tissue.id === id && tissue.ids !== undefined));
  for (const material of new Set(pool.flatMap((tissue) => tissue.materials))) {
    const sharing = pool.filter((tissue) => tissue.materials.includes(material));
    const found = new Map<string, number>();
    for (const style of STYLES) {
      const file = join(plant.folder, "🎭️styles", style, "🔣️.json");
      if (!existsSync(file)) continue;
      const volumes = (JSON.parse(readFileSync(file, "utf8")) as { rendition: { volumes: Record<string, { body?: VolumeSolid[] }> } }).rendition.volumes;
      for (const scale of SCALES) for (const solid of volumes[`${scale}`]?.body ?? []) if (solid.material === material && !found.has(solid.id) && !tissues.some((tissue) => tissue.materials.includes(material) && holds(tissue, solid.id))) found.set(solid.id, exposure(plant, centreOf(plant, solid)));
    }
    [...found.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1)).forEach(([id], i, all) => extra.get(sharing[Math.min(sharing.length - 1, Math.floor((i / all.length) * sharing.length))]!.id)!.push(`${id}$`));
  }
  return tissues.map((tissue) => ((extra.get(tissue.id)?.length ?? 0) === 0 ? tissue : { ...tissue, ids: [...tissue.ids!, ...extra.get(tissue.id)!.sort()] }));
}

/** 🪵️ A twig into every crown mass that holds no wood: for each mass that `pick` lets through and that the given axes (limbs of the asset and twigs every stage shows) reach no deeper than the share `deeper` of its radius (0 centre, 1 surface), one bowed, tapered twig from the nearest point of those axes to the centre of the mass. A mass then keeps hold of the plant while a stage shows it small, down to about that share of its size, and no leaf cluster hangs in the air when its neighbours fall. */
export function carriers(plant: Plant, scale: Scale, axes: readonly { readonly path: readonly Vec[]; readonly radii: readonly number[]; readonly bone: Slug }[], spec: { readonly seed: string; readonly deeper: number; readonly tipRadiusM: number; readonly pick?: (mass: Mass) => boolean }): Twig[] {
  const samples = axes.flatMap((axis) => axis.path.flatMap((p, i) => (i === 0 ? [{ p, r: axis.radii[0]!, bone: axis.bone }] : Array.from({ length: 4 }, (_, k) => ({ p: add(axis.path[i - 1]!, mul(sub(p, axis.path[i - 1]!), (k + 1) / 4)), r: axis.radii[i - 1]! + (axis.radii[i]! - axis.radii[i - 1]!) * ((k + 1) / 4), bone: axis.bone })))));
  const twigs: Twig[] = [];
  for (const m of plant.levels[scale].masses.filter(spec.pick ?? (() => true))) {
    let [depth, host] = [Infinity, samples[0]!];
    let [span, near] = [Infinity, samples[0]!];
    for (const sample of samples) {
      const d = depthIn(m, sample.p);
      if (d < depth) [depth, host] = [d, sample];
      const l = Math.hypot(sample.p[0] - m.centre[0], sample.p[1] - m.centre[1], sample.p[2] - m.centre[2]);
      if (l < span) [span, near] = [l, sample];
    }
    if (depth <= spec.deeper) continue;
    const from = depth < 1.2 ? host : near;
    const run = sub(m.centre, from.p);
    const length = Math.hypot(run[0], run[1], run[2]);
    if (length < 0.05) continue;
    const key = `${spec.seed}/${scale}/${m.id}`;
    const side = square(unit(run), UP);
    const bow = mul(side, length * (0.06 + 0.06 * rnd(`${key}/bow`)));
    const r0 = Math.max(spec.tipRadiusM * 1.3, Math.min(from.r * 0.6, 0.008 + 0.012 * length));
    const curve = smooth([from.p, add(add(from.p, mul(run, 0.5)), bow), add(m.centre, mul(unit(run), Math.min(0.25, Math.min(...m.radii) * 0.3)))], [r0, (r0 + spec.tipRadiusM) / 2, spec.tipRadiusM], 4);
    twigs.push({ key, bone: from.bone, order: 1, path: curve.path, radii: curve.values, lengthM: length });
  }
  return twigs;
}

/** 🌱️ Twigs rooted in the wood they leave. Limbs authored as meshes are read as centre lines, which lie up to a few centimetres beside the true mesh where a limb bends; a twig that starts on such a line then hangs beside its limb (the real check: 23 twigs of the English oak). Every twig of `order` 1 that starts within 12 cm of a mesh corner gets a first station inside the mesh: the mesh corner nearest to its start, drawn 60 % of the way to the middle of the twelve corners around it. Twigs of higher order and plants whose wood is no mesh are returned as they are. */
export function rooted(plant: Plant, scale: Scale, twigs: readonly Twig[]): Twig[] {
  const volume = plant.asset.volumes[`${scale}`];
  const wood = new Set(plant.levels[scale].wood.map((w) => w.id));
  const corners: Vec[][] = [];
  for (const solid of volume.status === "authored" ? volume.body : []) {
    const s = solid as unknown as { kind: string; vertices?: Vec[]; transform?: { translation?: Vec; rotation?: readonly number[]; scale?: Vec } };
    if (s.kind !== "polyhedron" || s.vertices === undefined || !wood.has(solid.id)) continue;
    const q = s.transform?.rotation;
    const spun = (v: Vec): Vec => { if (q === undefined) return v; const u: Vec = [q[0]!, q[1]!, q[2]!]; const t = mul(cross(u, v), 2); return add(add(v, mul(t, q[3]!)), cross(u, t)); };
    const k = s.transform?.scale ?? [1, 1, 1];
    corners.push(s.vertices.map((v) => world(plant.frames[solid.bone]!, add(spun([v[0] * k[0], v[1] * k[1], v[2] * k[2]]), s.transform?.translation ?? [0, 0, 0]))));
  }
  if (corners.length === 0) return [...twigs];
  const span = (a: Vec, b: Vec): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  return twigs.map((twig) => {
    if (twig.order !== 1) return twig;
    const start = twig.path[0]!;
    let [best, mesh, at] = [Infinity, corners[0]!, corners[0]![0]!];
    for (const list of corners) for (const v of list) { const d = span(v, start); if (d < best) [best, mesh, at] = [d, list, v]; }
    if (best > 0.12) return twig;
    const around = [...mesh].sort((a, b) => span(a, at) - span(b, at)).slice(0, 12);
    const middle = mul(around.reduce((sum, v) => add(sum, v), [0, 0, 0] as Vec), 1 / around.length);
    const root = add(at, mul(sub(middle, at), 0.6));
    return { ...twig, path: [root, ...twig.path], radii: [twig.radii[0]!, ...twig.radii], lengthM: twig.lengthM + span(root, start) };
  });
}
