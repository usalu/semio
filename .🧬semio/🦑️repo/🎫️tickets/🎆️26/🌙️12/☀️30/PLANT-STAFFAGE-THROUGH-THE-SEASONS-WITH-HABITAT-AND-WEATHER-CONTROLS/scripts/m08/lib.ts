/** 🧺️ What the four flowering shrubs of modeller m08 share on top of the season kit: where the authored blossom of a plant sits, shoots grown to exactly those places so that blossom never hangs in the air once the leaf masses are gone, and the swatch table of the five styles.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, dot, len, mix, mul, rnd, sub, unit, UP, world, type Plant, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";

/** 🎯️ An authored blossom solid as a place: its foot in the world, the direction it stands, its length along it and its half width. */
export type Bloom = { readonly id: Slug; readonly bone: Slug; readonly foot: Vec; readonly axis: Vec; readonly lengthM: number; readonly radiusM: number; readonly centre: Vec };

/** 🌼️ The authored solids of `material` at a scale as places. A revolve stands on its origin, a capsule on its thick end; an ellipsoid or polyhedron stands on the point of its surface nearest `towards` (default: plumb below its centre). */
export function bloomsOf(plant: Plant, scale: Scale, material: Slug, towards?: (centre: Vec) => Vec): Bloom[] {
  const volume = plant.asset.volumes[`${scale}`];
  const body: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
  return body.filter((solid) => solid.material === material).map((solid) => {
    const frame = plant.frames[solid.bone]!;
    const at = (p: readonly number[]): Vec => world(frame, p as unknown as Vec);
    const dir = (d: readonly number[]): Vec => unit(sub(at(d), frame.o));
    if (solid.kind === "revolve") {
      const [foot, axis] = [at(solid.origin), dir(solid.axis)];
      const lengthM = Math.max(...solid.profile.map((p) => p[0]));
      return { id: solid.id, bone: solid.bone, foot, axis, lengthM, radiusM: Math.max(...solid.profile.map((p) => p[1])), centre: add(foot, mul(axis, lengthM / 2)) };
    }
    if (solid.kind === "capsule") {
      const [a, b] = solid.r0 >= solid.r1 ? [at(solid.p0), at(solid.p1)] : [at(solid.p1), at(solid.p0)];
      return { id: solid.id, bone: solid.bone, foot: a, axis: unit(sub(b, a)), lengthM: len(sub(b, a)), radiusM: Math.max(solid.r0, solid.r1), centre: mix(a, b, 0.5) };
    }
    const t = solid.transform?.translation ?? [0, 0, 0];
    const s = solid.transform?.scale ?? [1, 1, 1];
    const radii: Vec = solid.kind === "ellipsoid" ? [solid.radii[0] * s[0], solid.radii[1] * s[1], solid.radii[2] * s[2]] : solid.kind === "polyhedron" ? ([0, 1, 2].map((i) => (Math.max(...solid.vertices.map((v) => v[i]!)) - Math.min(...solid.vertices.map((v) => v[i]!))) / 2 * s[i]!) as unknown as Vec) : [0.05, 0.05, 0.05];
    const centre = at(t);
    const r = Math.min(...radii);
    const axis = unit(sub(centre, towards === undefined ? add(centre, [0, -1, 0]) : towards(centre)));
    return { id: solid.id, bone: solid.bone, foot: add(centre, mul(axis, -r * 0.9)), axis, lengthM: 2 * r, radiusM: Math.max(...radii), centre };
  });
}

type Host = { readonly bone: Slug; readonly path: readonly Vec[]; readonly radii: readonly number[]; readonly order: number; readonly key: string };

function nearestOn(host: Host, p: Vec): { readonly q: Vec; readonly r: number; readonly d: number; readonly along: Vec } {
  let best = { q: host.path[0]!, r: host.radii[0]!, d: Infinity, along: UP };
  for (let i = 1; i < host.path.length; i++) {
    const [a, b] = [host.path[i - 1]!, host.path[i]!];
    const ab = sub(b, a);
    const t = Math.min(1, Math.max(0, dot(sub(p, a), ab) / Math.max(dot(ab, ab), 1e-12)));
    const q = mix(a, b, t);
    const d = len(sub(p, q));
    if (d < best.d) best = { q, r: host.radii[i - 1]! + (host.radii[i]! - host.radii[i - 1]!) * t, d, along: unit(ab) };
  }
  return best;
}

/** 🌿️ Shoots to given places: each target (a point and the direction a shoot arrives in) gets one smooth tapered shoot from the nearest wood that lies behind it, the nearest targets first; with `chain` every new shoot is wood for the later ones, so that neighbouring targets fork from one branch. `back` is how far before the target the control point of its curve lies against the arrival direction (share of its length; the shoot is one quadratic arc), `turn` how far it turns from the straight line into the arrival direction there (0 straight, 1 fully, default 0.6), `sweep` makes it leave along its host for that share of its length before it turns (a cubic arc without an elbow at the fork; a host that runs away from the target is followed less), `sag` bows it down by that share of its length (a cane arching under its head), `maxM` the longest shoot (a target further off is left out and returned in `missed`), `hostRadiusM` the thickest wood that carries shoots, `baseRadiusM` and `tipRadiusM` the thickness at fork and end, `slender` the length over base diameter that thins short shoots. */
export function spurs(plant: Plant, wood: readonly (Wood | Twig)[], targets: readonly { readonly key: string; readonly p: Vec; readonly axis: Vec }[], spec: { readonly seed: string; readonly back: number; readonly sag?: number; readonly maxM: number; readonly hostRadiusM: number; readonly baseRadiusM: number; readonly tipRadiusM: number; readonly slender?: number; readonly wander?: number; readonly turn?: number; readonly sweep?: number; readonly chain?: boolean }): { readonly twigs: Twig[]; readonly missed: string[] } {
  const hosts: Host[] = wood.map((w, i) => ({ bone: w.bone, path: w.path, radii: w.radii, order: "order" in w ? w.order : 0, key: "key" in w ? w.key : `w${i}` }));
  const reach = (p: Vec): number => Math.min(...hosts.filter((h) => Math.max(...h.radii) <= spec.hostRadiusM * 1.6).map((h) => nearestOn(h, p).d));
  const ordered = [...targets].sort((a, b) => reach(a.p) - reach(b.p));
  const twigs: Twig[] = [];
  const missed: string[] = [];
  for (const target of ordered) {
    let best: { host: Host; q: Vec; r: number; cost: number; d: number; along: Vec } | undefined;
    for (const host of hosts) {
      const hit = nearestOn(host, target.p);
      if (hit.r > spec.hostRadiusM || hit.d < 1e-4) continue;
      const behind = dot(unit(sub(target.p, hit.q)), target.axis);
      const cost = hit.d * (2.2 - 1.2 * behind) * (1 + 0.08 * host.order);
      if (best === undefined || cost < best.cost) best = { host, q: hit.q, r: hit.r, cost, d: hit.d, along: hit.along };
    }
    if (best === undefined || best.d > spec.maxM) { missed.push(target.key); continue; }
    const lengthM = best.d;
    const arrive = unit(mix(unit(sub(target.p, best.q)), target.axis, spec.turn ?? 0.6));
    const jitter: Vec = [(rnd(`${spec.seed}/${target.key}/x`) - 0.5) * lengthM * (spec.wander ?? 0.06), 0, (rnd(`${spec.seed}/${target.key}/z`) - 0.5) * lengthM * (spec.wander ?? 0.06)];
    const free = add(add(sub(target.p, mul(arrive, lengthM * spec.back)), [0, -(spec.sag ?? 0) * lengthM, 0]), jitter);
    const floor = spec.sag === undefined ? Math.min(best.q[1], target.p[1] - 0.12 * lengthM) : -Infinity;
    const control: Vec = [free[0], Math.max(free[1], floor), free[2]];
    const sections = Math.max(4, Math.min(10, Math.round(lengthM / 0.07)));
    const r0 = Math.max(spec.tipRadiusM, Math.min(best.r * 0.8, spec.baseRadiusM, lengthM / (2 * (spec.slender ?? 30))));
    const straight = unit(sub(target.p, best.q));
    const leave = spec.sweep === undefined ? undefined : add(best.q, mul(unit(add(best.along, mul(straight, 0.6 - 2 * Math.min(0, dot(best.along, straight))))), lengthM * spec.sweep));
    const path = Array.from({ length: sections + 1 }, (_, i) => { const t = i / sections; return leave === undefined ? add(add(mul(best.q, (1 - t) ** 2), mul(control, 2 * (1 - t) * t)), mul(target.p, t * t)) : add(add(mul(best.q, (1 - t) ** 3), mul(leave, 3 * (1 - t) ** 2 * t)), add(mul(control, 3 * (1 - t) * t * t), mul(target.p, t ** 3))); });
    const radii = path.map((_, i) => r0 + (spec.tipRadiusM - r0) * (i / sections) ** 0.8);
    const twig: Twig = { key: `${spec.seed}/${target.key}`, bone: best.host.bone, order: best.host.order + 1, path, radii, lengthM: path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0) };
    twigs.push(twig);
    if (spec.chain ?? false) { const keep = Math.max(2, Math.ceil(path.length * 0.7)); hosts.push({ bone: twig.bone, path: path.slice(0, keep), radii: radii.slice(0, keep), order: twig.order, key: twig.key }); }
  }
  return { twigs, missed };
}

/** 📍️ The end of each twig as a place whose key is the twig's, pointing as the twig ends. */
export const endSite = (plant: Plant, twig: Twig, exposureOf: (p: Vec) => number): Site => {
  const [a, b] = [twig.path[twig.path.length - 2]!, twig.path[twig.path.length - 1]!];
  return { key: `${twig.key}/tip`, p: b, axis: unit(sub(b, a)), out: unit(sub(b, a)), r: twig.radii[twig.radii.length - 1]!, bone: twig.bone, order: twig.order, exposure: exposureOf(b) };
};

/** 🎭️ The swatches of the five style renditions, from one row per material: [aquarell, futuristic, goofy, manga, retro]. */
export const swatchTable = (rows: Readonly<Record<Slug, readonly [Slug, Slug, Slug, Slug, Slug]>>) => Object.fromEntries((["aquarell", "futuristic", "goofy", "manga", "retro"] as const).map((style, i) => [style, Object.fromEntries(Object.entries(rows).map(([material, row]) => [material, row[i]!]))]));

/** 🍃️ The outline of an entire leaf blade in its own plane, stalk at the origin, tip at [`lengthM`, 0]: `widest` is where along the blade it is broadest (0.3 ovate and heart-shaped, 0.5 elliptic, 0.65 obovate), `stalk` the share of the length the stalk takes, `notch` cuts a heart-shaped base (share of the half width the base lobes reach back). */
export function blade(spec: { readonly lengthM: number; readonly widthM: number; readonly widest: number; readonly stalk?: number; readonly notch?: number }): [number, number][] {
  const [l, w] = [spec.lengthM, spec.widthM / 2];
  const x0 = (spec.stalk ?? 0.1) * l;
  const h = Math.max(l * 0.012, 0.0006);
  const power = Math.log(0.5) / Math.log(spec.widest);
  const upper: [number, number][] = [[0, h], [x0, h]];
  const steps = 9;
  for (let i = 1; i < steps; i++) {
    const t = i / steps;
    const back = spec.notch === undefined ? 0 : spec.notch * w * Math.max(0, 1 - t / spec.widest) ** 2;
    upper.push([x0 + (l - x0) * t - back, w * Math.sin(Math.PI * t ** power) ** 0.85]);
  }
  upper.push([l, 0]);
  const q = (x: number): number => Math.round(x * 1e4) / 1e4;
  return [...upper, ...upper.slice(0, -1).reverse().map(([x, y]) => [x, -y] as [number, number])].map(([x, y]) => [q(x), q(y)]);
}

/** 🔗️ Grown twigs with their forks closed: a twig whose first point lies outside every other axis (the kit bends the outer part of a parent after its children forked from it) gets that point moved onto the centre line of the nearest wood or twig. */
export function rooted(wood: readonly Wood[], twigs: readonly Twig[]): Twig[] {
  const hosts: Host[] = [...wood.map((w, i) => ({ bone: w.bone, path: w.path, radii: w.radii, order: 0, key: `w${i}` })), ...twigs.map((t) => ({ bone: t.bone, path: t.path, radii: t.radii, order: t.order, key: t.key }))];
  return twigs.map((twig) => {
    let best: { q: Vec; gap: number } | undefined;
    for (const host of hosts) {
      if (host.key === twig.key || host.order > twig.order) continue;
      const hit = nearestOn(host, twig.path[0]!);
      if (best === undefined || hit.d - hit.r < best.gap) best = { q: hit.q, gap: hit.d - hit.r };
    }
    return best === undefined || best.gap < -0.001 ? twig : { ...twig, path: [best.q, ...twig.path.slice(1)] };
  });
}

/** 🫀️ Solids made one organ: every run of `each` consecutive solids gets the tag `organ-<name>-<n>`, so that the pieces of one cluster (stalk, rings, end) appear, leave and scale together. */
export const organs = <S extends VolumeSolid>(name: string, each: number, solids: readonly S[]): S[] => solids.map((solid, i) => ({ ...solid, tags: [...(solid.tags ?? []), `organ-${name}-${Math.floor(i / each) + 1}`] }));

/** 👯️ Two places for the paired end buds of an opposite-leaved shoot whose end bud is missing: each stands `angleDeg` off the shoot end, to either side. */
export function pairedTips(sites: readonly Site[], angleDeg: number): Site[] {
  return sites.flatMap((site) => {
    const side = unit(sub([rnd(`${site.key}/px`) - 0.5, 0.2, rnd(`${site.key}/pz`) - 0.5], mul(site.axis, dot([rnd(`${site.key}/px`) - 0.5, 0.2, rnd(`${site.key}/pz`) - 0.5], site.axis))));
    const [c, s] = [Math.cos((angleDeg * Math.PI) / 180), Math.sin((angleDeg * Math.PI) / 180)];
    return [1, -1].map((sign, k) => ({ ...site, key: `${site.key}/pair${k}`, out: unit(add(mul(site.axis, c), mul(side, sign * s))) }));
  });
}

/** 🪵️ Wood of one scale as twigs of the order 0, for a coarser scale at which the plant leaves its stems out: the season draws them on as slender axes. */
export const woodTwigs = (wood: readonly Wood[]): Twig[] => wood.map((w) => ({ key: `wood/${w.id}`, bone: w.bone, order: 0, path: w.path, radii: w.radii, lengthM: w.path.slice(1).reduce((sum, p, i) => sum + len(sub(p, w.path[i]!)), 0) }));

/** 🧵️ Solids declared slender: thinner than the printable feature and drawn as outlines. */
export const slender = <S extends VolumeSolid>(solids: readonly S[]): S[] => solids.map((solid) => ({ ...solid, slender: true }));

/** 🧍️ Places that keep their distance: a place is kept when no place kept before it on another twig lies within `minM` (places of one twig are spaced by their nodes). Organs on places closer than their own length touch one another, and an organ whose only hold while it is small is a neighbour that has not come yet hangs in the air. */
export function apart(sites: readonly Site[], minM: number): Site[] {
  const twigOf = (site: Site): string => site.key.replace(/\/n[^/]*$/u, "");
  const kept: Site[] = [];
  for (const site of sites) if (!kept.some((other) => twigOf(other) !== twigOf(site) && len(sub(other.p, site.p)) < minM)) kept.push(site);
  return kept;
}
