/** 🪴️ Authoring helpers of modeller m17 on top of the season kit: organs as single closed meshes whose first vertex is their point of attachment, so that a look can grow them about their base.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import type { Slug, Vector2, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { measureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧊️solids/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { add, cross, dot, facing, len, local, mul, sub, unit, world, type Dress, type Plant, type Vec } from "../kit/🟦️.ts";

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: Vec): [number, number, number] => [q4(p[0]), q4(p[1]), q4(p[2])];
const pad = (n: number): string => String(n).padStart(2, "0");

/** 🏷️ The fields every solid carries. */
export const head = (dress: Dress, bone: Slug, n: number) => ({ id: `${dress.prefix}-${pad(n)}`, bone, material: dress.material, role: dress.role ?? ("body" as const), tone: dress.tone });

/** 🔪️ A cross-section of a blade: centre, unit side and normal, half width, how far the margins rise over the midrib (as a share of the half width) and the thickness at the midrib. */
export type Rib = { readonly c: Vec; readonly side: Vec; readonly normal: Vec; readonly half: number; readonly cup?: number; readonly thick: number };

/** 🍃️ A closed mesh through cross-sections in order, each a kite (left margin, upper midrib, right margin, lower midrib): a petiole where it is narrow, a channelled or cupped blade where it is broad. The attachment is the centre of the first section. */
export function blade(plant: Plant, bone: Slug, ribs: readonly Rib[], dress: Dress, n: number, more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  const points: Vec[] = [ribs[0]!.c];
  for (const rib of ribs) {
    const lift = mul(rib.normal, (rib.cup ?? 0) * rib.half);
    points.push(add(add(rib.c, mul(rib.side, -rib.half)), lift), add(rib.c, mul(rib.normal, rib.thick / 2)), add(add(rib.c, mul(rib.side, rib.half)), lift), add(rib.c, mul(rib.normal, -rib.thick / 2)));
  }
  points.push(ribs[ribs.length - 1]!.c);
  const triangles: [number, number, number][] = [];
  const at = (i: number, k: number): number => 1 + 4 * i + (k % 4);
  for (let k = 0; k < 4; k++) triangles.push([0, at(0, k + 1), at(0, k)]);
  for (let i = 0; i + 1 < ribs.length; i++) for (let k = 0; k < 4; k++) triangles.push([at(i, k), at(i, k + 1), at(i + 1, k + 1)], [at(i, k), at(i + 1, k + 1), at(i + 1, k)]);
  const end = points.length - 1;
  for (let k = 0; k < 4; k++) triangles.push([end, at(ribs.length - 1, k), at(ribs.length - 1, k + 1)]);
  const volume = triangles.reduce((sum, [a, b, c]) => sum + dot(points[a]!, cross(points[b]!, points[c]!)), 0);
  return { ...head(dress, bone, n), kind: "polyhedron", vertices: points.map((p) => v4(local(frame, p))), triangles: volume >= 0 ? triangles : triangles.map(([a, b, c]) => [a, c, b] as [number, number, number]), ...more } as VolumeSolid;
}

/** 📄️ A flat sheet: the outline `profile` (own x, y in metres) laid with its origin at `origin`, x along `x` and y towards `y`, `thick` metres thick. */
export function plate(plant: Plant, bone: Slug, origin: Vec, x: Vec, y: Vec, profile: readonly Vector2[], thick: number, dress: Dress, n: number, more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  return { ...head(dress, bone, n), kind: "extrude", plane: "xy", profile: profile.map(([a, b]) => [q4(a), q4(b)] as Vector2), from: q4(-thick / 2), to: q4(thick / 2), transform: { translation: v4(local(frame, origin)), rotation: facing(frame, x, y) }, ...more } as VolumeSolid;
}

/** 🥕️ A round tapering body between two points: bud, spear, stalk. */
export function cone(plant: Plant, bone: Slug, p0: Vec, p1: Vec, r0: number, r1: number, dress: Dress, n: number, more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  return { ...head(dress, bone, n), kind: "capsule", p0: v4(local(frame, p0)), p1: v4(local(frame, p1)), r0: q4(r0), r1: q4(r1), ...more } as VolumeSolid;
}

/** 🥚️ An ellipsoid with its own x along `x` and y towards `y`. */
export function egg(plant: Plant, bone: Slug, centre: Vec, x: Vec, y: Vec, radii: Vec, dress: Dress, n: number, more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = plant.frames[bone]!;
  return { ...head(dress, bone, n), kind: "ellipsoid", radii: v4(radii), transform: { translation: v4(local(frame, centre)), rotation: facing(frame, x, y) }, ...more } as VolumeSolid;
}

/** 📌️ How far the point a look resizes a solid about (its point nearest the axis of its bone) lies from where it is attached, metres: a solid that grows must not leave its seat. */
export function seat(plant: Plant, solid: VolumeSolid, attached: Vec): number {
  const { base } = measureOf(solid, qualityOf(plant.asset));
  return len(sub(world(plant.frames[solid.bone]!, base as Vec), attached));
}

/** 🚨️ Refuses solids whose resize point lies further than `within` from their attachment. */
export function seated(plant: Plant, pairs: readonly (readonly [VolumeSolid, Vec])[], within: number): void {
  for (const [solid, attached] of pairs) {
    const off = seat(plant, solid, attached);
    if (off > within) throw new Error(`${solid.id}: resizes about a point ${(off * 1000).toFixed(0)} mm from its attachment`);
  }
}

/** 🧭️ A horizontal unit vector at `deg` degrees from ahead towards the left. */
export const heading = (deg: number): Vec => [Math.cos((deg * Math.PI) / 180), 0, Math.sin((deg * Math.PI) / 180)];
/** ↗️ A unit vector `deg` degrees off plumb towards the horizontal direction `out`. */
export const lean = (out: Vec, deg: number): Vec => unit(add(mul([0, 1, 0], Math.cos((deg * Math.PI) / 180)), mul(unit(out), Math.sin((deg * Math.PI) / 180))));

/** 🎭️ What a seasonal material is to a style that knows only a handful of swatches. */
export type Hue = "leaf" | "young" | "yellow" | "ochre" | "brown" | "dark" | "dry" | "flower" | "snow" | "bronze" | "berry" | "soil" | "pot" | "terracotta" | "compost" | "wood" | "stem" | "coir" | "timber" | "steel";
const HUES: Record<"goofy" | "aquarell" | "manga" | "futuristic" | "retro", Record<Hue, Slug>> = {
  goofy: { leaf: "grass", young: "grass", yellow: "sunflower", ochre: "sunflower", brown: "shade", dark: "ink", dry: "shade", flower: "cream", snow: "cream", bronze: "cherry", berry: "ink", soil: "shade", pot: "sky", terracotta: "cherry", compost: "shade", wood: "shade", stem: "grass", coir: "sunflower", timber: "shade", steel: "shade" },
  aquarell: { leaf: "sap-green", young: "sap-green-pale", yellow: "yellow-ochre-pale", ochre: "yellow-ochre", brown: "burnt-sienna", dark: "sepia", dry: "yellow-ochre-pale", flower: "ultramarine-pale", snow: "paper", bronze: "alizarin", berry: "neutral-tint", soil: "burnt-sienna-pale", pot: "yellow-ochre-pale", terracotta: "burnt-sienna", compost: "sepia", wood: "sepia", stem: "sap-green", coir: "burnt-sienna", timber: "yellow-ochre", steel: "neutral-tint" },
  manga: { leaf: "tone-light", young: "white", yellow: "tone-light", ochre: "tone-light", brown: "tone-dark", dark: "black", dry: "tone-light", flower: "white", snow: "white", bronze: "tone-dark", berry: "black", soil: "tone-light", pot: "white", terracotta: "white", compost: "tone-dark", wood: "black", stem: "black", coir: "tone-light", timber: "white", steel: "tone-dark" },
  futuristic: { leaf: "holo", young: "cyan", yellow: "glow", ochre: "hull-lift", brown: "hull", dark: "hull-deep", dry: "visor", flower: "magenta", snow: "glow", bronze: "magenta", berry: "hull-deep", soil: "hull", pot: "hull", terracotta: "hull-deep", compost: "hull-deep", wood: "hull", stem: "hull-lift", coir: "hull", timber: "hull-deep", steel: "hull" },
  retro: { leaf: "teal-flat", young: "mustard-flat", yellow: "mustard-flat", ochre: "mustard", brown: "burnt-orange-flat", dark: "brown-black", dry: "cream", flower: "cream", snow: "cream", bronze: "burnt-orange-flat", berry: "brown-black", soil: "brown-black", pot: "burnt-orange-flat", terracotta: "burnt-orange-flat", compost: "brown-black", wood: "brown-black", stem: "mustard-flat", coir: "brown-black", timber: "brown-black", steel: "brown-black" },
};
/** 🖍️ The swatches of all five styles for seasonal materials named by their {@link Hue}. */
export const swatches = (hues: Readonly<Record<Slug, Hue>>) => Object.fromEntries(Object.entries(HUES).map(([style, table]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, table[hue]]))]));

/** 📜️ The provenance of a season file of this ticket. */
export const provenance = (en: string, de: string) => ({ author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en, de } });

/** 🪪️ The whole ids (each ending in `$`) of the solids of the given materials that `holds` accepts by id and bone, over the asset and every style rendition at every scale: a tissue named so holds in every style, however the style names its solids. */
export function idsOf(plant: Plant, materials: readonly Slug[], holds: (id: string, bone: Slug) => boolean): string[] {
  type Volumes = Record<string, { body?: readonly { id: string; bone: Slug; material: Slug }[] }>;
  const styles = `${plant.folder}/🎭️styles`;
  const sources: Volumes[] = [plant.asset.volumes as unknown as Volumes, ...(existsSync(styles) ? readdirSync(styles).filter((style) => existsSync(`${styles}/${style}/🔣️.json`)).map((style) => (JSON.parse(readFileSync(`${styles}/${style}/🔣️.json`, "utf8")).rendition.volumes ?? {}) as Volumes) : [])];
  const ids = new Set<string>();
  for (const volumes of sources) for (const volume of Object.values(volumes)) for (const solid of volume.body ?? []) if (materials.includes(solid.material) && holds(solid.id, solid.bone)) ids.add(`${solid.id}$`);
  return [...ids].sort();
}

/** 🚧️ Refuses tissues that share a solid id of a common material. */
export function disjoint(tissues: readonly { readonly id: Slug; readonly materials: readonly Slug[]; readonly ids?: readonly string[] }[]): void {
  const seen = new Map<string, Slug>();
  for (const tissue of tissues) for (const material of tissue.materials) for (const id of tissue.ids ?? []) {
    const key = `${material}\n${id}`;
    if (seen.has(key)) throw new Error(`tissues "${seen.get(key)}" and "${tissue.id}" both hold ${id} of ${material}`);
    seen.set(key, tissue.id);
  }
}
