/** 🍁️ What the four maples share beyond the kit: upright flower corymbs and hanging racemes as one organ each, bunches of paired winged fruits, corky ridges on twigs, and the swatches of a season by the kind of every material. Every species passes its own numbers.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { SeasonSwatches } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, along, axisSolid, blob, cross, DOWN, dot, facing, featureOf, GOLDEN, len, local, mul, rad, rnd, square, stepped, sub, sway, turn, unit, UP, type Dress, type Plant, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";
import { meshes } from "../r8/asset.ts";
import type { Mesh } from "../r8/leaf.ts";

/** 🦶️ Where an organ leaves its twig: on the bark towards the side the place points to, at the centre line for an end. */
export const foot = (site: Site): Vec => {
  const side = sub(site.out, mul(site.axis, dot(site.out, site.axis)));
  return len(side) < 1e-3 ? site.p : add(site.p, mul(unit(side), site.r * 0.7));
};

/** 🪢️ The direction an organ takes: as the place points at `hang` 0, plumb at 1, splayed a little by chance. */
export const hung = (site: Site, hang: number, splay = 0.12): Vec => unit(add(add(mul(site.out, 1 - Math.abs(hang)), mul(hang >= 0 ? DOWN : UP, Math.abs(hang))), [sway(`${site.key}/hx`) * splay, 0, sway(`${site.key}/hz`) * splay]));

/** 🏷️ A dress whose prefix makes the solid `n` a piece of the organ `n` of its place. */
const piece = (dress: Dress, word: string): Dress => ({ ...dress, prefix: `${dress.prefix}${word}` });

/** 💐️ An upright flower cluster per place as one closed solid that stands on the very end of its shoot: short stalks that fan out of one point into a round head of `knots` floret knots in two rings, `widthM` across and `heightM` high, knobbly all round. `rise` 0 follows the shoot, 1 stands plumb upright. */
export function bouquets(plant: Plant, sites: readonly Site[], spec: { readonly material: string; readonly tone: number; readonly prefix: string; readonly widthM: number; readonly heightM: number; readonly knots: number; readonly rise: number }): VolumeSolid[] {
  return meshes(plant, spec, sites.map((site) => {
    const d = unit(add(mul(site.axis, 1 - spec.rise), mul(UP, spec.rise)));
    const side = turn(square(d, UP), d, 6.283 * rnd(`${site.key}/bouquet`));
    const size = 0.85 + 0.3 * rnd(`${site.key}/bouquet-size`);
    const [r, h, n] = [(spec.widthM * size) / 2, spec.heightM * size, spec.knots * 2];
    const ring = (height: number, radius: number, dent: number, phase: number): Vec[] => Array.from({ length: n }, (_, i) => add(add(site.p, mul(d, h * height)), mul(turn(side, d, (6.283 * (i + phase)) / n), r * radius * (i % 2 === 0 ? 1 : dent))));
    const rings = [ring(0.3, 0.3, 0.8, 0), ring(0.56, 1, 0.7, 0), ring(0.82, 0.9, 0.72, 1), ring(1, 0.5, 0.7, 0)];
    const points: Vec[] = [site.p, ...rings.flat(), add(site.p, mul(d, h * 0.97))];
    const at = (k: number, i: number): number => 1 + k * n + (i % n);
    const faces: [number, number, number][] = [];
    for (let i = 0; i < n; i++) {
      faces.push([0, at(0, i + 1), at(0, i)], [points.length - 1, at(3, i), at(3, i + 1)]);
      for (const k of [0, 1, 2]) faces.push([at(k, i), at(k, i + 1), at(k + 1, i + 1)], [at(k, i), at(k + 1, i + 1), at(k + 1, i)]);
    }
    const volume = faces.reduce((sum, [i, j, k]) => sum + dot(cross(sub(points[i]!, site.p), sub(points[j]!, site.p)), sub(points[k]!, site.p)), 0);
    return { bone: site.bone, mesh: { points, faces: volume >= 0 ? faces : faces.map(([i, j, k]): [number, number, number] => [i, k, j]) } satisfies Mesh };
  }));
}

/** 🌼️ An upright rounded corymb per place, one organ: `rings` rings of `count` floret knots of `flowerM`, the outermost `widthM` wide at the height `lengthM` and the inner ones domed above it, a knot at the heart when `heart` is set and a stalk when `stalk` is given. With one ring and knots that meet in the middle a corymb is one solid. `rise` 0 follows the place, 1 stands plumb upright. */
export function corymbs(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly flowerM: number; readonly widthM: number; readonly lengthM: number; readonly count: number; readonly rings?: number; readonly heart?: boolean; readonly rise: number; readonly stalk?: Dress }): VolumeSolid[] {
  const feature = featureOf(scale);
  const floret = Math.max(spec.flowerM, feature) / 2;
  return sites.flatMap((site, i) => {
    const frame = plant.frames[site.bone]!;
    const from = foot(site);
    const d = hung(site, -spec.rise, 0.2);
    const side = turn(square(d, UP), d, rnd(`${site.key}/side`) * 6.283);
    const size = 0.8 + 0.4 * rnd(`${site.key}/size`);
    const [length, width] = [Math.max(spec.lengthM * size, floret), spec.widthM * size];
    const rings = spec.rings ?? 1;
    const solids: VolumeSolid[] = [];
    if (spec.stalk !== undefined) solids.push(axisSolid(plant, site.bone, [from, add(from, mul(d, length))], [feature / 2, feature / 2], piece(spec.stalk, "stalk"), i + 1));
    for (let k = 0; k < rings; k++) {
      const t = (k + 1) / rings;
      const ring = Math.max(floret * 0.7, (width / 2 - floret) * t);
      const each = Math.max(3, Math.min(spec.count, Math.round((2 * Math.PI * ring) / (floret * 1.5))));
      solids.push({ ...blob(plant, site.bone, add(add(from, mul(d, length * (1 - 0.22 * t * t))), mul(side, ring)), d, side, [floret * 0.85, floret, floret], piece(spec, k === 0 ? "" : `ring${k}`), i + 1), repeat: stepped(frame, each, from, d, (2 * Math.PI) / each + 0.2 * k) });
    }
    if (spec.heart === true) solids.push(blob(plant, site.bone, add(from, mul(d, length)), d, side, [floret * 0.9, floret * 1.1, floret * 1.1], piece(spec, "heart"), i + 1));
    return solids;
  });
}

/** 🍇️ A hanging raceme or tassel per place, one organ: knots of florets of `flowerM` on a spiral down the outer `cover` share of `lengthM`, `widthM` wide at the top and narrowing by chance of place, hanging by `hang`; with `stalk` the bare upper share gets a stalk, without it the knots begin on the twig. */
export function tassels(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly flowerM: number; readonly widthM: number; readonly lengthM: number; readonly count: number; readonly hang: number; readonly cover?: number; readonly stalk?: Dress }): VolumeSolid[] {
  const feature = featureOf(scale);
  const floret = Math.max(spec.flowerM, feature) / 2;
  return sites.flatMap((site, i) => {
    const frame = plant.frames[site.bone]!;
    const from = foot(site);
    const d = hung(site, spec.hang, 0.1);
    const side = turn(square(d, UP), d, rnd(`${site.key}/side`) * 6.283);
    const length = spec.lengthM * (0.7 + 0.6 * rnd(`${site.key}/size`));
    const start = spec.stalk === undefined ? floret * 0.4 : length * (1 - (spec.cover ?? 0.8));
    const pitch = (length - start - floret) / Math.max(1, spec.count - 1);
    const knots: VolumeSolid = { ...blob(plant, site.bone, add(add(from, mul(d, start)), mul(side, Math.max(spec.widthM / 2 - floret, floret * 0.45))), d, side, [floret * 1.25, floret, floret], spec, i + 1), repeat: stepped(frame, spec.count, from, d, GOLDEN, pitch) };
    return spec.stalk === undefined ? [knots] : [axisSolid(plant, site.bone, [from, add(from, mul(d, length))], [feature / 2, feature / 2], piece(spec.stalk, "stalk"), i + 1), knots];
  });
}

/** 🚁️ A bunch of paired winged fruits per place, one organ of two solids: a stalk of `stalkM` hanging by `hang`, and `pairs` double samaras down its outer half, every wing a sheet of `wingM` by `widthM`; the two wings of a pair stand `openDeg` apart (180 flat in one line, 90 a right angle, less a narrow V) and each pair is turned against the one above. */
export function samaras(plant: Plant, scale: Scale, sites: readonly Site[], spec: Dress & { readonly wingM: number; readonly widthM: number; readonly pairs: number; readonly stalkM: number; readonly hang: number; readonly openDeg: number; readonly stalk: Dress }): VolumeSolid[] {
  const feature = featureOf(scale);
  const [wing, width] = [Math.max(spec.wingM, feature), Math.max(spec.widthM, feature)];
  return sites.flatMap((site, i) => {
    const frame = plant.frames[site.bone]!;
    const from = foot(site);
    const d = hung(site, spec.hang, 0.16);
    const stalk = spec.stalkM * (0.75 + 0.5 * rnd(`${site.key}/stalk`));
    const first = spec.pairs === 1 ? stalk : stalk * 0.5;
    const pitch = spec.pairs === 1 ? 0 : (stalk - first) / (spec.pairs - 1) / 2;
    const side = turn(square(d, UP), d, rnd(`${site.key}/turn`) * 6.283);
    const lean = turn(d, cross(d, side), rad(spec.openDeg / 2 + 8 * sway(`${site.key}/open`)));
    return [
      axisSolid(plant, site.bone, [from, add(from, mul(d, stalk))], [feature / 2, feature / 2], piece(spec.stalk, "stalk"), i + 1),
      { ...blob(plant, site.bone, add(add(from, mul(d, first)), mul(lean, wing * 0.48)), lean, d, [wing / 2, width / 2, Math.max(width / 30, 0.0004)], spec, i + 1), repeat: stepped(frame, 2 * spec.pairs, from, d, Math.PI + (spec.pairs === 1 ? 0 : 0.62), pitch) },
    ];
  });
}

/** 🧱️ Corky ridges on the stretch of a twig that is two years and older, one solid a twig: a flattened sleeve over the part of the twig between `minRadiusM` and `maxRadiusM` thick within the shares `from`..`to` of its length, `heightM` proud of the bark across and flush with it the other way, the flat side turned by chance from twig to twig, so that the twig reads winged and angular. */
export function cork(plant: Plant, scale: Scale, twigs: readonly Twig[], spec: Dress & { readonly heightM: number; readonly from: number; readonly to: number; readonly stepM: number; readonly minRadiusM: number; readonly maxRadiusM: number }): VolumeSolid[] {
  const feature = featureOf(scale);
  const height = Math.max(spec.heightM, feature * 0.5);
  const round = (x: number): number => Math.round(x * 1e4) / 1e4;
  const solids: VolumeSolid[] = [];
  for (const t of twigs) {
    const frame = plant.frames[t.bone]!;
    const stations: { readonly p: Vec; readonly d: Vec; readonly r: number }[] = [];
    for (let s = t.lengthM * spec.from; s <= t.lengthM * spec.to; s += spec.stepM) {
      const at = along(t.path, t.radii, s);
      if (at.r >= spec.minRadiusM && at.r <= spec.maxRadiusM) stations.push(at);
    }
    if (stations.length < 3) continue;
    const spin = rnd(`${t.key}/cork`) * Math.PI;
    solids.push({ id: `${spec.prefix}-${String(solids.length + 1).padStart(3, "0")}`, bone: t.bone, material: spec.material, role: spec.role ?? "body", tone: spec.tone, kind: "loft", sections: stations.map((at, k) => {
      const wing = turn(square(at.d, UP), at.d, spin + 0.5 * sway(`${t.key}/cork/${k}`));
      const fade = k === 0 || k === stations.length - 1 ? 0.55 : 0.85 + 0.3 * rnd(`${t.key}/cork/${k}/h`);
      const p = local(frame, at.p);
      return { at: [round(p[0]), round(p[1]), round(p[2])] as [number, number, number], rx: round(at.r + height * fade), ry: round(Math.max(at.r * 1.04, feature / 2)), rotation: facing(frame, wing, cross(at.d, wing)) };
    }), capStart: true, capEnd: true });
  }
  return solids;
}

/** 👑️ The crown masses of a ring-built maple (`r<ring>-<n>` in rings from the base up, `t-r<ring>-<n>` their small tufts, `cap`) as three disjoint sets of id prefixes that do not lie in level bands: `first` the rings from `firstFrom` up, the cap and one flank (the masses 1 and 10 to 19) of the rings from `flankFrom`; `last` the rings up to `lastTo` and a patch of the ring above; `main` the rest. */
export function crownSets(rings: number, firstFrom: number, flankFrom: number, lastTo: number): { readonly first: string[]; readonly main: string[]; readonly last: string[] } {
  const [first, main, last]: [string[], string[], string[]] = [["cap"], [], []];
  for (let k = 1; k <= rings; k++) {
    if (k >= firstFrom) first.push(`r${k}-`, `t-r${k}-`);
    else if (k <= lastTo) last.push(`r${k}-`, `t-r${k}-`);
    else {
      main.push(`t-r${k}-`);
      for (let digit = 1; digit <= 9; digit++) (digit === 1 && k >= flankFrom ? first : k === lastTo + 1 && (digit === 2 || digit === 3) ? last : main).push(`r${k}-${digit}`);
    }
  }
  return { first, main, last };
}

/** 🎨️ The kind of colour a material is, which every style answers with one of its swatches. */
export type Kind = "bark" | "twig" | "bud" | "green" | "shade" | "young" | "bronze" | "yellow" | "orange" | "red" | "brown" | "straw" | "blossom" | "snow" | "dark";

const STYLES: Readonly<Record<string, Readonly<Record<Kind, Slug>>>> = {
  aquarell: { bark: "neutral-tint", twig: "burnt-sienna", bud: "alizarin", green: "sap-green", shade: "sap-green", young: "sap-green-pale", bronze: "burnt-sienna-pale", yellow: "yellow-ochre", orange: "burnt-sienna-pale", red: "alizarin", brown: "burnt-sienna", straw: "yellow-ochre-pale", blossom: "sap-green-pale", snow: "paper", dark: "sepia" },
  futuristic: { bark: "hull", twig: "hull-lift", bud: "magenta", green: "holo", shade: "visor", young: "cyan", bronze: "hull-lift", yellow: "glow", orange: "magenta", red: "magenta", brown: "hull-lift", straw: "hull-lift", blossom: "cyan", snow: "glow", dark: "hull-deep" },
  goofy: { bark: "shade", twig: "shade", bud: "cherry", green: "grass", shade: "grass", young: "grass", bronze: "sunflower", yellow: "sunflower", orange: "sunflower", red: "cherry", brown: "shade", straw: "sunflower", blossom: "sunflower", snow: "cream", dark: "ink" },
  manga: { bark: "tone-dark", twig: "black", bud: "black", green: "tone-light", shade: "tone-dark", young: "white", bronze: "tone-light", yellow: "white", orange: "tone-light", red: "tone-dark", brown: "tone-dark", straw: "tone-light", blossom: "white", snow: "white", dark: "black" },
  retro: { bark: "brown-black", twig: "brown-black", bud: "burnt-orange-flat", green: "teal-flat", shade: "teal", young: "mustard-flat", bronze: "burnt-orange", yellow: "mustard-flat", orange: "burnt-orange-flat", red: "burnt-orange-flat", brown: "burnt-orange", straw: "mustard", blossom: "mustard-flat", snow: "cream", dark: "brown-black" },
};

/** 🎭️ The swatches of a season: every seasonal material by its {@link Kind}, every material of the plant as the style rendition of the plant paints it most often. */
export function swatchesOf(plant: Plant, kinds: Readonly<Record<Slug, Kind>>): SeasonSwatches {
  return Object.fromEntries(Object.entries(STYLES).map(([style, byKind]) => {
    const folder = join(plant.folder, "🎭️styles", style);
    const votes = new Map<string, Map<string, number>>();
    for (const file of readdirSync(folder)) JSON.stringify(JSON.parse(readFileSync(join(folder, file), "utf8")), (_, value: unknown) => {
      const solid = value as { material?: unknown; swatch?: unknown } | null;
      if (solid !== null && typeof solid === "object" && typeof solid.material === "string" && typeof solid.swatch === "string") votes.set(solid.material, new Map([...(votes.get(solid.material) ?? []), [solid.swatch, (votes.get(solid.material)?.get(solid.swatch) ?? 0) + 1]]));
      return value;
    });
    const own = Object.fromEntries([...votes].map(([material, counts]) => [material, [...counts].sort((a, b) => b[1] - a[1])[0]![0]]));
    return [style, { ...own, ...Object.fromEntries(Object.entries(kinds).map(([material, kind]) => [material, byKind[kind]])) }];
  })) as SeasonSwatches;
}
