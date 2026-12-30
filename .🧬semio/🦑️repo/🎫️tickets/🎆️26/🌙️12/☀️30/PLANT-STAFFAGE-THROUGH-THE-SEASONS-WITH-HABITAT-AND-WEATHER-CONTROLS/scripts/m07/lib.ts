/** 🍏️ Helpers of modeller m07 (apple, crab apple, hawthorn, rowan) on top of the season kit: short shoots as twigs, flower clusters that are one solid, thorns, fruit lying on the ground, the authored fruit of an asset as places, and the swatches of the five styles.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, along, blob, cross, depthIn, DOWN, exposure, featureOf, GOLDEN, len, mix, mul, outward, rad, rnd, square, stepped, sub, sway, turn, unit, UP, world, type Dress, type Mass, type Plant, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";

/** 🪵️ The wood of the asset as twigs, so that places can be taken along it. */
export const asTwigs = (wood: readonly Wood[]): Twig[] => wood.map((w) => ({ key: w.id, bone: w.bone, order: 0, path: w.path, radii: w.radii, lengthM: w.path.slice(1).reduce((sum, p, i) => sum + len(sub(p, w.path[i]!)), 0) }));

/** 🦴️ Short shoots at places: each a crooked stub of about `lengthM` that leaves the wood as the place points, bends by `kinkDeg` at every one of its `joints` and leans to the sky by `lift` (negative hangs); `radiusM` thick at the foot (never thicker than its host) and `endShare` of that at the end. Apple spurs are stubby and knobbed, thorns straight and pointed (`endShare` 0.3, no kink). */
export function shortShoots(plant: Plant, scale: Scale, sites: readonly Site[], spec: { readonly seed: string; readonly lengthM: number; readonly radiusM: number; readonly kinkDeg: number; readonly joints?: number; readonly lift?: number; readonly endShare?: number; readonly vary?: number }): Twig[] {
  const least = featureOf(scale) / 2;
  return sites.map((site) => {
    const key = `${site.key}/${spec.seed}`;
    const joints = spec.joints ?? 2;
    const lengthM = spec.lengthM * (1 - (spec.vary ?? 0.35) + 2 * (spec.vary ?? 0.35) * rnd(`${key}/length`));
    const r0 = Math.max(least, Math.min(site.r * 0.8, spec.radiusM));
    const path: Vec[] = [add(site.p, mul(site.out, site.r * 0.2))];
    let d = unit(add(site.out, mul(UP, spec.lift ?? 0)));
    for (let j = 0; j < joints; j++) {
      path.push(add(path[j]!, mul(d, (j === 0 ? site.r * 0.8 : 0) + lengthM / joints)));
      d = unit(add(turn(d, square(d, [sway(`${key}/${j}/kx`), sway(`${key}/${j}/ky`), sway(`${key}/${j}/kz`)]), rad(spec.kinkDeg)), mul(UP, (spec.lift ?? 0) * 0.5)));
    }
    return { key, bone: site.bone, order: site.order + 1, path, radii: path.map((_, i) => Math.max(least * (spec.endShare !== undefined && spec.endShare < 0.5 ? 0.5 : 1), r0 * (1 - (1 - (spec.endShare ?? 0.85)) * (i / joints) ** 2))), lengthM: lengthM + site.r * 0.8 };
  });
}

/** 🌸️ A flower cluster as one solid a place: `count` open flowers, each a shallow cup of `flowerM`, standing in a ring `spreadDeg` off the direction of the place on stalks of `stalkM`. With `dome` the cups lie on a flat dome (a corymb seen as a plate): the ring is `widthM` across. */
export function cluster(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly flowerM: number; readonly count: number; readonly stalkM: number; readonly spreadDeg: number; readonly hang?: number; readonly depth?: number }): VolumeSolid[] {
  const size = Math.max(spec.flowerM, featureOf(scale) * 1.12);
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const d = unit(add(add(mul(site.out, 1 - (spec.hang ?? 0)), mul(DOWN, spec.hang ?? 0)), [sway(`${site.key}/cx`) * 0.25, sway(`${site.key}/cy`) * 0.15, sway(`${site.key}/cz`) * 0.25]));
    const side = turn(square(d, UP), d, rnd(`${site.key}/side`) * 6.283);
    const ray = turn(d, cross(d, side), rad(spec.spreadDeg * (0.85 + 0.3 * rnd(`${site.key}/open`))));
    const count = Math.max(3, Math.round(spec.count + sway(`${site.key}/count`) * 1.2));
    return { ...blob(plant, site.bone, add(site.p, mul(ray, site.r + spec.stalkM + size * 0.2)), ray, side, [Math.max(size * (spec.depth ?? 0.22), featureOf(scale) / 2), size / 2, size / 2], spec, i + 1), repeat: stepped(frame, count, site.p, d, (2 * Math.PI) / count) };
  });
}

/** 🍎️ Fruit lying on the ground under the crown: `rings` rings about the foot of the crown axis out to `radiusM`, each one repeated round fruit of `sizeM` resting on the ground (role `ground`), denser under the drip line. */
export function windfalls(plant: Plant, scale: Scale, spec: Dress & { readonly radiusM: number; readonly rings: number; readonly sizeM: number; readonly each: number; readonly inner?: number }): VolumeSolid[] {
  const bone = plant.asset.rig.root;
  const frame = plant.frames[bone]!;
  const size = Math.max(spec.sizeM, featureOf(scale));
  return Array.from({ length: spec.rings }, (_, i) => {
    const key = `${spec.prefix}/fall/${i}`;
    const r = spec.radiusM * ((spec.inner ?? 0.25) + (1 - (spec.inner ?? 0.25)) * Math.sqrt((i + rnd(`${key}/r`)) / spec.rings));
    const origin: Vec = [plant.crown.centre[0] + sway(`${key}/x`) * spec.radiusM * 0.14, 0, plant.crown.centre[2] + sway(`${key}/z`) * spec.radiusM * 0.14];
    const count = Math.max(2, Math.round(spec.each * (0.5 + rnd(`${key}/n`))));
    const yaw = rnd(`${key}/yaw`) * 6.283;
    return { ...blob(plant, bone, add(origin, [r * Math.cos(yaw), size * 0.45, r * Math.sin(yaw)]), UP, [1, 0, 0], [size * 0.45, size / 2, size / 2], { ...spec, role: spec.role ?? "ground" }, i + 1), repeat: stepped(frame, count, origin, UP, GOLDEN * (0.8 + 0.4 * rnd(`${key}/step`))) };
  });
}

/** 📍️ The solids of the asset of one material at a scale as places (centre of their points in the world), pointing down from the bone that carries them: where the authored fruit hangs. */
export function authored(plant: Plant, scale: Scale, material: Slug): Site[] {
  const volume = plant.asset.volumes[`${scale}`];
  const body = volume.status === "authored" ? volume.body : [];
  return body.filter((s) => s.material === material && s.kind === "polyhedron").map((s) => {
    if (s.kind !== "polyhedron") throw new Error("no polyhedron");
    const frame = plant.frames[s.bone]!;
    const k = s.transform?.scale ?? [1, 1, 1];
    const points = s.vertices.map((p) => world(frame, add([p[0] * k[0], p[1] * k[1], p[2] * k[2]], s.transform?.translation ?? [0, 0, 0])));
    const p = mul(points.reduce((sum, q) => add(sum, q), [0, 0, 0] as Vec), 1 / points.length);
    return { key: s.id, p, axis: DOWN, out: DOWN, r: Math.max(...points.map((q) => len(sub(q, p)))), bone: s.bone, order: 0, exposure: exposure(plant, p) };
  });
}

/** 🪢️ The twigs that hang together with the wood: a twig stays when its foot lies in the wood of the asset or in a twig that stays (within `gapM` of its skin). Grown branches whose parent fell to the budget or the least length would otherwise float. */
export function rooted(wood: readonly Wood[], twigs: readonly Twig[], gapM = 0.01): Twig[] {
  const reaches = (axis: { readonly path: readonly Vec[]; readonly radii: readonly number[] }, p: Vec): boolean => axis.path.slice(1).some((b, i) => {
    const a = axis.path[i]!;
    const ab = sub(b, a);
    const t = Math.min(1, Math.max(0, ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / Math.max(len(ab) ** 2, 1e-12)));
    return len(sub(p, add(a, mul(ab, t)))) <= Math.max(axis.radii[i]!, axis.radii[i + 1]!) + gapM;
  });
  const kept: Twig[] = [];
  let loose = [...twigs];
  for (let changed = true; changed; ) {
    changed = false;
    const still: Twig[] = [];
    for (const twig of loose) {
      if (wood.some((w) => reaches(w, twig.path[0]!)) || kept.some((k) => reaches(k, twig.path[0]!))) { kept.push(twig); changed = true; }
      else still.push(twig);
    }
    loose = still;
  }
  const order = new Map(twigs.map((t, i) => [t.key, i]));
  return kept.sort((a, b) => order.get(a.key)! - order.get(b.key)!);
}

/** 🖊️ The id prefixes of the drawn marks of a plant that carry neither material nor region and whose id matches `pattern` (leaf marks and crown arcs), for the `strokes` of a tissue: every such id without its trailing number. */
export function marks(plant: Plant, pattern: RegExp): string[] {
  const found = new Set<string>();
  for (const representation of Object.values(plant.asset.representations) as { geometry?: Record<string, readonly { id: string; material?: string; region?: string }[]> }[])
    for (const shapes of Object.values(representation.geometry ?? {}))
      for (const shape of shapes) if (shape.material === undefined && shape.region === undefined && pattern.test(shape.id)) found.add(shape.id.replace(/\d+(-mvs)?$/u, ""));
  const all = [...found].sort();
  return all.filter((id) => !all.some((other) => other !== id && id.startsWith(other)));
}

/** 🫥️ Whether a twig lies inside the crown masses along its whole length (every station within `depth` of a mass, 1 its surface): such wood is hidden by the leaves in summer, the rest shows in front of or between the lobes and belongs to the bare seasons. */
export const covered = (twig: Twig, masses: readonly Mass[], depth = 0.95): boolean => twig.path.every((p) => masses.some((m) => depthIn(m, p) < depth));

/** 🎀️ Organs strung along twigs, many to a solid: every stretch of `everyM` of a twig (from the share `from` to `to` of its length, twigs of at least `minM`) is one solid, `count` copies of one organ on a spiral about the chord of the stretch. `cup`: a shallow open flower of `sizeM` facing away from the wood. `ball`: a round bud, berry or pome of `sizeM` on a stalk of `stalkM`, hanging by `hang`. `leaf`: an oval blade of `sizeM` by `widthM` standing `spreadDeg` off the wood. `tuft`: a leaf rosette as one full oval body of `sizeM` by `widthM`, standing `spreadDeg` off the wood (small leaves drawn singly are all outline). `most` keeps that many stretches, an even hashed choice among those at least `least` exposed. Blossom and young leaves of a spur-bearing tree wreathe the wood this way; a single cluster a place cannot give that mass at a drawable number of solids. */
export function garland(plant: Plant, scale: Scale, twigs: readonly Twig[], spec: Dress & { readonly seed: string; readonly organ: "cup" | "ball" | "leaf" | "tuft"; readonly sizeM: number; readonly widthM?: number; readonly stalkM?: number; readonly hang?: number; readonly spreadDeg?: number; readonly everyM: number; readonly count: number; readonly most: number; readonly minM?: number; readonly from?: number; readonly to?: number; readonly least?: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const size = Math.max(spec.sizeM, feature * 1.12);
  const stretches: { readonly key: string; readonly twig: Twig; readonly at: number }[] = [];
  for (const twig of twigs) {
    if (twig.lengthM < (spec.minM ?? spec.everyM)) continue;
    const [lo, hi] = [(spec.from ?? 0.1) * twig.lengthM, (spec.to ?? 1) * twig.lengthM];
    for (let j = 0, at = lo; at + spec.everyM * 0.6 <= hi; j++, at += spec.everyM) if (exposure(plant, along(twig.path, twig.radii, at).p) >= (spec.least ?? 0)) stretches.push({ key: `${spec.seed}/${twig.key}/${j}`, twig, at });
  }
  const chosen = [...stretches].sort((a, b) => rnd(`${a.key}/take`) - rnd(`${b.key}/take`)).slice(0, spec.most).sort((a, b) => (a.key < b.key ? -1 : 1));
  return chosen.map(({ key, twig, at }, i) => {
    const frame = plant.frames[twig.bone]!;
    const [a, b] = [along(twig.path, twig.radii, at), along(twig.path, twig.radii, Math.min(at + spec.everyM, twig.lengthM))];
    const axis = unit(sub(b.p, a.p));
    const run = Math.max(len(sub(b.p, a.p)), 1e-3);
    const side = turn(square(axis, UP), axis, rnd(`${key}/side`) * 6.283);
    const count = Math.max(2, Math.round(spec.count * (0.75 + 0.5 * rnd(`${key}/count`))));
    const repeat = stepped(frame, count, a.p, axis, GOLDEN * (0.9 + 0.2 * rnd(`${key}/step`)), (run * 0.92) / count);
    if (spec.organ === "cup") {
      const ray = unit(add(mul(side, 0.9), mul(axis, 0.25)));
      return { ...blob(plant, twig.bone, add(a.p, mul(ray, a.r + size * 0.2)), ray, axis, [Math.max(size * 0.24, feature / 2), size / 2, size / 2], spec, i + 1), repeat };
    }
    if (spec.organ === "ball") {
      const d = unit(add(mul(side, 1 - (spec.hang ?? 0)), mul(DOWN, spec.hang ?? 0)));
      return { ...blob(plant, twig.bone, add(a.p, mul(d, a.r * 0.5 + (spec.stalkM ?? 0) + size * 0.42)), d, axis, [size / 2, size / 2, size / 2], spec, i + 1), repeat };
    }
    const lay = unit(add(mul(side, Math.sin(rad(spec.spreadDeg ?? 55))), mul(axis, Math.cos(rad(spec.spreadDeg ?? 55)))));
    const width = Math.max(spec.widthM ?? size * 0.6, feature * 1.12);
    if (spec.organ === "tuft") return { ...blob(plant, twig.bone, add(a.p, mul(lay, size * 0.42)), lay, cross(lay, axis), [size / 2, width / 2, Math.max(width / 3, feature * 0.56)], spec, i + 1), repeat };
    return { ...blob(plant, twig.bone, add(a.p, mul(lay, size * 0.5)), lay, cross(lay, axis), [size / 2, width / 2, 0.0005], spec, i + 1), repeat };
  });
}

/** 🫧️ Places on the skin of crown masses, for what a species carries on the outside of its leafed crown: on every mass that is at least `least` exposed, `per` points on the half that looks away from the crown axis and to the sky, sunk `sinkM` under the ellipsoid, left out where another mass covers them; each points along the normal of the ellipsoid there. They ride on the bone of the mass and need its tissue at full share and size. */
export function onMasses(plant: Plant, masses: readonly Mass[], spec: { readonly seed: string; readonly per: number; readonly sinkM: number; readonly least?: number; readonly most?: number }): Site[] {
  const sites: Site[] = [];
  for (const m of masses) {
    if (exposure(plant, m.centre) < (spec.least ?? 0)) continue;
    const lean = unit(add(mul(outward(plant, m.centre), 0.8), mul(UP, 0.75)));
    for (let k = 0; k < spec.per; k++) {
      const key = `${spec.seed}/${m.id}/${k}`;
      const d = unit(add(lean, [sway(`${key}/x`) * 0.9, sway(`${key}/y`) * 0.6, sway(`${key}/z`) * 0.9]));
      const reach = 1 / Math.hypot(...[0, 1, 2].map((i) => (d[0] * m.axes[i]![0] + d[1] * m.axes[i]![1] + d[2] * m.axes[i]![2]) / m.radii[i]!));
      const p = add(m.centre, mul(d, Math.max(reach - spec.sinkM, reach * 0.5)));
      if (masses.some((other) => other !== m && depthIn(other, add(p, mul(d, spec.sinkM + 0.03))) < 1)) continue;
      const normal = unit([0, 1, 2].reduce((sum, i) => add(sum, mul(m.axes[i]!, (d[0] * m.axes[i]![0] + d[1] * m.axes[i]![1] + d[2] * m.axes[i]![2]) / m.radii[i]! ** 2)), [0, 0, 0] as Vec));
      sites.push({ key, p, axis: normal, out: normal, r: 0, bone: m.bone, order: 0, exposure: exposure(plant, p) });
    }
  }
  return spec.most === undefined ? sites : [...sites].sort((a, b) => rnd(`${a.key}/take`) - rnd(`${b.key}/take`)).slice(0, spec.most);
}

/** 🌤️ Bearing shoots that carry an organ out of the foliage: from every place a short shoot runs away from the crown masses that hold it (their centres behind it, a little to the sky) until it stands `proudM` clear of them all, at most `mostM` long; places buried deeper are left out. The shoots belong to the wood part, the organs sit at their ends ({@link tips}): blossom and fruit of species that flower in leaf show on the crown and still hang on wood when the leaves are gone. */
export function bearers(plant: Plant, scale: Scale, sites: readonly Site[], masses: readonly Mass[], spec: { readonly seed: string; readonly radiusM: number; readonly proudM: number; readonly mostM: number; readonly leastM?: number; readonly lift?: number }): Twig[] {
  const least = featureOf(scale) / 2;
  const made: Twig[] = [];
  for (const site of sites) {
    const holding = masses.filter((m) => depthIn(m, site.p) < 1);
    const away = holding.reduce((sum, m) => add(sum, unit(sub(site.p, m.centre))), mul(outward(plant, site.p), 0.6) as Vec);
    const d = unit(add(add(away, mul(UP, spec.lift ?? 0.5)), mul(site.axis, 0.5)));
    let rise = spec.leastM ?? 0.04;
    while (rise <= spec.mostM && masses.some((m) => depthIn(m, add(site.p, mul(d, rise - spec.proudM))) < 1)) rise += 0.02;
    if (rise > spec.mostM) continue;
    const r = Math.max(least, Math.min(site.r, spec.radiusM));
    const bend = unit(add(d, mul(site.axis, 0.6)));
    const path: Vec[] = [site.p, add(site.p, mul(bend, rise * 0.5)), add(add(site.p, mul(bend, rise * 0.5)), mul(d, rise * 0.5))];
    made.push({ key: `${site.key}/${spec.seed}`, bone: site.bone, order: site.order + 1, path, radii: [r, r, Math.max(least, r * 0.9)], lengthM: rise });
  }
  return made;
}

/** ↗️ Places turned to the sky by `lift` (0 as they are, 1 plumb up): flower clusters and young leaves stand up from the wood whichever way a spur points. */
export const lifted = (sites: readonly Site[], lift: number): Site[] => sites.map((s) => ({ ...s, out: unit(mix(s.out, UP, lift)), axis: unit(mix(s.axis, UP, lift)) }));

/** 🎨️ The kind of colour a seasonal material is, for choosing its swatch in every style. */
export type Hue = "green" | "fresh" | "yellow" | "orange" | "red" | "pink" | "white" | "brown" | "grey" | "dark" | "snow";
const SWATCH: Record<string, Record<Hue, string>> = {
  aquarell: { green: "sap-green", fresh: "sap-green-pale", yellow: "yellow-ochre", orange: "burnt-sienna-pale", red: "alizarin", pink: "alizarin-pale", white: "paper", brown: "burnt-sienna", grey: "neutral-tint-pale", dark: "sepia", snow: "paper" },
  futuristic: { green: "visor", fresh: "holo", yellow: "glow", orange: "magenta", red: "magenta", pink: "magenta", white: "glow", brown: "hull", grey: "hull-lift", dark: "hull-deep", snow: "hull-lift" },
  goofy: { green: "grass", fresh: "grass", yellow: "sunflower", orange: "sunflower", red: "cherry", pink: "cherry", white: "cream", brown: "shade", grey: "shade", dark: "ink", snow: "cream" },
  manga: { green: "tone-dark", fresh: "tone-light", yellow: "tone-light", orange: "tone-dark", red: "black", pink: "tone-light", white: "white", brown: "tone-dark", grey: "tone-light", dark: "black", snow: "white" },
  retro: { green: "teal-flat", fresh: "mustard-flat", yellow: "mustard", orange: "burnt-orange", red: "burnt-orange-flat", pink: "burnt-orange", white: "cream", brown: "brown-black", grey: "cream", dark: "brown-black", snow: "cream" },
};
/** 🖌️ The swatches of the five styles for seasonal materials by their {@link Hue}. */
export const swatchesFor = (hues: Readonly<Record<Slug, Hue>>): Record<string, Record<Slug, string>> => Object.fromEntries(Object.entries(SWATCH).map(([style, by]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, by[hue]]))]));
