/** 🧺️ Helpers of modeller m05 on top of the season kit: axes of polyhedral shoots, handcrafted whips, stalked organs that keep stalk and head together, snow caps, and the swatches of the five styles.
 * @see ../kit/🟦️.ts — the kit */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, axisSolid, blob, cross, DOWN, depthIn, dot, featureOf, len, local, mul, rnd, square, sub, sway, unit, UP, world, type Dress, type Mass, type Plant, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";

const pad = (n: number): string => String(n).padStart(3, "0");
const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: Vec): [number, number, number] => [q4(p[0]), q4(p[1]), q4(p[2])];
/** 📏️ The length of a path. */
export const lengthOf = (path: readonly Vec[]): number => path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);

/** 🦴️ The centre line of a polyhedral shoot of the asset: its vertices binned along the longest own axis into `stations` slices, each the centroid and mean radius, in the world. */
export function shootAxis(plant: Plant, scale: Scale, id: Slug, stations = 7): Twig {
  const volume = plant.asset.volumes[`${scale}`];
  const solid = (volume.status === "authored" ? volume.body : []).find((s) => s.id === id);
  if (solid === undefined || solid.kind !== "polyhedron") throw new Error(`${plant.id} 1:${scale}: no polyhedron "${id}"`);
  const frame = plant.frames[solid.bone]!;
  const v = solid.vertices as unknown as Vec[];
  const span = [0, 1, 2].map((i) => Math.max(...v.map((p) => p[i]!)) - Math.min(...v.map((p) => p[i]!)));
  const k = span.indexOf(Math.max(...span));
  const lo = Math.min(...v.map((p) => p[k]!));
  const centres: Vec[] = [];
  for (let i = 0; i < stations; i++) {
    const slice = v.filter((p) => p[k]! >= lo + (span[k]! * i) / stations - 1e-6 && p[k]! <= lo + (span[k]! * (i + 1)) / stations + 1e-6);
    if (slice.length >= 3) centres.push(mul(slice.reduce((s, p) => add(s, p), [0, 0, 0] as Vec), 1 / slice.length));
  }
  const off = (p: Vec, i: number): number => { const [a, b] = [centres[Math.max(0, i - 1)]!, centres[Math.min(centres.length - 1, i + 1)]!]; const d = unit(sub(b, a)); const r = sub(p, centres[i]!); return len(sub(r, mul(d, dot(r, d)))); };
  const radii = centres.map((c, i) => { const near = v.filter((p) => centres.every((o, j) => j === i || len(sub(p, o)) >= len(sub(p, c)))); return near.length === 0 ? 0.01 : near.reduce((s, p) => s + off(p, i), 0) / near.length; });
  const path = centres.map((c) => world(frame, c));
  return { key: `asset/${id}`, bone: solid.bone, order: 1, path, radii, lengthM: lengthOf(path) };
}

/** 🎋️ A handcrafted whip: from `start` along `dir`, bending by `bend` of its length towards `towards` over its run, `lengthM` long, from `r0` to `r1`; with `inside` given it is shortened until its tip lies in one of the crown masses (never under `minM`). */
export function whip(key: string, bone: Slug, start: Vec, dir: Vec, spec: { readonly lengthM: number; readonly r0: number; readonly r1: number; readonly towards?: Vec; readonly bend?: number; readonly wobble?: number; readonly sections?: number; readonly order?: number; readonly inside?: readonly Mass[]; readonly minM?: number }): Twig {
  const n = spec.sections ?? 6;
  const make = (lengthM: number): Vec[] => {
    const path: Vec[] = [start];
    let d = unit(dir);
    const side = square(d, [sway(`${key}/wx`), 0.2, sway(`${key}/wz`)]);
    for (let i = 1; i <= n; i++) {
      d = unit(add(add(d, mul(spec.towards ?? UP, (spec.bend ?? 0) / n)), mul(side, (spec.wobble ?? 0) * Math.sin((i * Math.PI * 1.3) / n + rnd(`${key}/ph`) * 6) / n)));
      path.push(add(path[i - 1]!, mul(d, lengthM / n)));
    }
    return path;
  };
  let lengthM = spec.lengthM;
  let path = make(lengthM);
  if (spec.inside !== undefined) while (lengthM > (spec.minM ?? 0.5) && !spec.inside.some((m) => depthIn(m, path[path.length - 1]!) <= 1)) { lengthM *= 0.92; path = make(lengthM); }
  return { key, bone, order: spec.order ?? 1, path, radii: Array.from({ length: n + 1 }, (_, i) => spec.r0 + (spec.r1 - spec.r0) * (i / n) ** 0.85), lengthM: lengthOf(path) };
}

/** 🧵️ An organ on a stalk: a slender stalk from the place, hanging by `hang` (0 as the place points, 1 plumb), and `heads` bodies along it (the share of the stalk length each sits at, its three semi-axes), all of one organ (`<stalk prefix>-NNN`, `<head prefix>-NNN`, `<second prefix>-NNN`), so that they appear, grow and fall together. */
export function stalked(plant: Plant, scale: Scale, sites: readonly Site[], spec: { readonly stalk: Dress; readonly heads: readonly { readonly dress: Dress; readonly at: number; readonly radii: Vec }[]; readonly stalkM: number; readonly hang: number; readonly splay?: number; readonly stalkRadiusM?: number; readonly vary?: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const solids: VolumeSolid[] = [];
  sites.forEach((site, i) => {
    const side0 = sub(site.out, mul(site.axis, dot(site.out, site.axis)));
    const foot = len(side0) < 1e-3 ? site.p : add(site.p, mul(unit(side0), site.r * 0.7));
    const d = unit(add(add(mul(site.out, 1 - spec.hang), mul(DOWN, spec.hang)), [sway(`${site.key}/sx`) * (spec.splay ?? 0.12), 0, sway(`${site.key}/sz`) * (spec.splay ?? 0.12)]));
    const lengthM = spec.stalkM * (1 + (spec.vary ?? 0.25) * sway(`${site.key}/sl`));
    const r = Math.max(spec.stalkRadiusM ?? 0, feature / 2);
    const frame = plant.frames[site.bone]!;
    if (lengthM > 0) solids.push({ id: `${spec.stalk.prefix}-${pad(i + 1)}`, bone: site.bone, material: spec.stalk.material, role: spec.stalk.role ?? "body", tone: spec.stalk.tone, ...(lengthM >= 40 * r ? { slender: true } : {}), kind: "capsule", p0: v4(local(frame, foot)), p1: v4(local(frame, add(foot, mul(d, lengthM)))), r0: q4(r), r1: q4(r) });
    for (const head of spec.heads) {
      const radii = head.radii.map((x) => Math.max(x, feature / 2)) as unknown as Vec;
      const b = blob(plant, site.bone, add(foot, mul(d, lengthM * head.at + radii[0] * (head.at >= 1 ? 0.8 : 0))), d, square(d, site.axis), radii, head.dress, i + 1);
      solids.push(b);
    }
  });
  return solids;
}

/** ❄️ Snow caps: a flat ellipsoid of `depthM` on top of every world point given with its radius, on its bone. */
export const caps = (plant: Plant, spots: readonly { readonly p: Vec; readonly r: number; readonly bone: Slug }[], dress: Dress, depthM: number, first = 1): VolumeSolid[] => spots.map((s, i) => blob(plant, s.bone, add(s.p, mul(UP, s.r * 0.75)), [1, 0, 0], UP, [s.r * 0.95, Math.max(depthM * 0.6, s.r * 0.3), s.r * 0.9], dress, first + i));

/** 🎨️ The colour `t` of the way from one sRGB hex colour to another. */
export function between(a: string, b: string, t: number): string {
  const part = (hex: string, i: number): number => parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16);
  return `#${[0, 1, 2].map((i) => Math.round(part(a, i) + (part(b, i) - part(a, i)) * t).toString(16).padStart(2, "0")).join("")}`;
}

/** 🖍️ What a material is to a style that paints with a few swatches. */
export type Hue = "fresh" | "green" | "deep" | "yellow" | "orange" | "red" | "purple" | "brown" | "straw" | "grey" | "dark" | "cream" | "snow";
const STYLE: Readonly<Record<"aquarell" | "futuristic" | "goofy" | "manga" | "retro", Readonly<Record<Hue, Slug>>>> = {
  aquarell: { fresh: "sap-green-pale", green: "sap-green", deep: "sap-green", yellow: "yellow-ochre", orange: "burnt-sienna-pale", red: "alizarin", purple: "alizarin", brown: "burnt-sienna", straw: "yellow-ochre-pale", grey: "neutral-tint-pale", dark: "sepia", cream: "yellow-ochre-pale", snow: "paper" },
  futuristic: { fresh: "holo", green: "visor", deep: "hull-lift", yellow: "glow", orange: "magenta", red: "magenta", purple: "hull", brown: "hull", straw: "hull-lift", grey: "hull-lift", dark: "hull-deep", cream: "glow", snow: "glow" },
  goofy: { fresh: "grass", green: "grass", deep: "grass", yellow: "sunflower", orange: "sunflower", red: "cherry", purple: "cherry", brown: "shade", straw: "sunflower", grey: "shade", dark: "ink", cream: "cream", snow: "cream" },
  manga: { fresh: "white", green: "tone-light", deep: "tone-dark", yellow: "white", orange: "tone-light", red: "tone-dark", purple: "black", brown: "tone-dark", straw: "tone-light", grey: "tone-light", dark: "black", cream: "white", snow: "white" },
  retro: { fresh: "mustard-flat", green: "teal-flat", deep: "teal", yellow: "mustard-flat", orange: "burnt-orange", red: "burnt-orange-flat", purple: "brown-black", brown: "burnt-orange-flat", straw: "mustard", grey: "cream", dark: "brown-black", cream: "cream", snow: "cream" },
};
/** 🎭️ The swatches of the five styles for materials given by their {@link Hue}. */
export const swatches = (hues: Readonly<Record<Slug, Hue>>): Record<string, Record<Slug, Slug>> => Object.fromEntries(Object.entries(STYLE).map(([style, table]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, table[hue]]))]));

/** 🪵️ A wood axis of the asset as a twig, so that places and organs work on it. */
export const asTwig = (w: Wood, order = 0): Twig => ({ key: `asset/${w.id}`, bone: w.bone, order, path: w.path, radii: w.radii, lengthM: lengthOf(w.path) });
/** 🧭️ A unit vector tilted `tilt` radians off `axis` at the azimuth `azimuth` about it. */
export const tilted = (axis: Vec, tilt: number, azimuth: number): Vec => {
  const e1 = square(axis, [1, 0, 0]);
  const e2 = cross(axis, e1);
  return unit(add(mul(axis, Math.cos(tilt)), mul(add(mul(e1, Math.cos(azimuth)), mul(e2, Math.sin(azimuth))), Math.sin(tilt))));
};
export { axisSolid };

/** 🏹️ A rod from `start` to `end` that leaves along `lead` and bows into the straight line (a quadratic curve through `sections` stations), from `r0` to `r1`. */
export function reach(key: string, bone: Slug, start: Vec, end: Vec, lead: Vec, r0: number, r1: number, sections = 5, order = 1): Twig {
  const control = add(start, mul(unit(lead), len(sub(end, start)) * 0.45));
  const path = Array.from({ length: sections + 1 }, (_, i) => { const t = i / sections; return add(add(mul(start, (1 - t) ** 2), mul(control, 2 * t * (1 - t))), mul(end, t * t)); });
  return { key, bone, order, path, radii: path.map((_, i) => r0 + (r1 - r0) * (i / sections) ** 0.85), lengthM: lengthOf(path) };
}
/** 🎯️ The end of a crown mass farthest from a point, drawn in to `share` of its long semi-axis. */
export function farEnd(m: Mass, from: Vec, share = 0.8): Vec {
  const k = m.radii.indexOf(Math.max(...m.radii));
  const [a, b] = [add(m.centre, mul(m.axes[k]!, m.radii[k]! * share)), add(m.centre, mul(m.axes[k]!, -m.radii[k]! * share))];
  return len(sub(a, from)) > len(sub(b, from)) ? a : b;
}
/** 🧲️ The places the validator accepts for a part judged alone: inside a crown mass (drawn in to `share` of its ellipsoid) or on wood of the asset itself (keys starting `asset/` without a grown side shoot). */
export const held = (plant: Plant, scale: Scale, sites: readonly Site[], share = 0.8): Site[] => sites.filter((s) => /^asset\/[^/]+\/(n|tip)/u.test(s.key) || plant.levels[scale].masses.some((m) => depthIn(m, s.p) <= share));
/** 🩻️ The plant with the true centre lines of its polyhedral wood: the kit reads a polyhedron as the long axis of its box, which is wrong for a limb that runs askew in its bone; here it is sliced into `stations` (see {@link shootAxis}). */
export function trueWood(plant: Plant, stations = 4): Plant {
  const levels = Object.fromEntries(([50, 100, 200, 500] as const).map((s) => {
    const volume = plant.asset.volumes[`${s}`];
    const kinds = new Map((volume.status === "authored" ? volume.body : []).map((solid) => [solid.id, solid.kind]));
    return [s, { ...plant.levels[s], wood: plant.levels[s].wood.map((w) => { if (kinds.get(w.id) !== "polyhedron") return w; const axis = shootAxis(plant, s, w.id, stations); const o = plant.frames[w.bone]!.o; const flip = axis.path.length >= 2 && len(sub(axis.path[0]!, o)) > len(sub(axis.path[axis.path.length - 1]!, o)); return axis.path.length < 2 ? w : { ...w, path: flip ? [...axis.path].reverse() : axis.path, radii: flip ? [...axis.radii].reverse() : axis.radii }; }) }];
  })) as unknown as Plant["levels"];
  return { ...plant, levels };
}
/** 🎚️ Twigs as solids like the kit's, the cross-section of every station between `fromR` and `toR` widened by `wingM` in one plane: the corky wings of sweetgum or field maple. */
export function winged(solids: readonly VolumeSolid[], fromR: number, toR: number, wingM: number): VolumeSolid[] {
  return solids.map((solid) => solid.kind !== "loft" ? solid : { ...solid, sections: solid.sections.map((s) => (s.rx >= fromR && s.rx <= toR ? { ...s, ry: q4(s.rx + wingM) } : s)) });
}
/** 🧲️ The side shoots the validator accepts for a part judged alone: those that leave their branch inside a crown mass drawn in to `share`. */
export const heldTwigs = (plant: Plant, scale: Scale, twigs: readonly Twig[], share = 0.8): Twig[] => twigs.filter((t) => plant.levels[scale].masses.some((m) => depthIn(m, t.path[0]!) <= share));
/** 🔗️ The rings of fallen leaves that hang together with the foot of the plant: a ring stays when one of its leaves lies within `reachM` of a leaf of a ring that stays, starting from the rings that come within `footM` of the plant's axis. The validator wants every solid of a part to reach the plant through its own part. */
export function chained(solids: readonly VolumeSolid[], reachM: number, footM: number): VolumeSolid[] {
  const spots = solids.map((solid) => {
    const at = (solid.transform?.translation ?? [0, 0, 0]) as Vec;
    const r = solid.repeat;
    if (r === undefined) return [at];
    const o = (r.origin ?? [0, 0, 0]) as Vec;
    return Array.from({ length: r.count }, (_, k) => { const a = (r.rotationRad ?? 0) * k; const [x, z] = [at[0] - o[0], at[2] - o[2]]; return [o[0] + x * Math.cos(a) + z * Math.sin(a), at[1], o[2] - x * Math.sin(a) + z * Math.cos(a)] as Vec; });
  });
  const kept = new Set<number>();
  let front = spots.map((_, i) => i).filter((i) => spots[i]!.some((p) => Math.hypot(p[0], p[2]) <= footM));
  while (front.length > 0) {
    front.forEach((i) => kept.add(i));
    const reached = front.flatMap((i) => spots[i]!);
    front = spots.map((_, i) => i).filter((i) => !kept.has(i) && spots[i]!.some((p) => reached.some((q) => Math.hypot(p[0] - q[0], p[2] - q[2]) <= reachM)));
  }
  return solids.filter((_, i) => kept.has(i));
}
