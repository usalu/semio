/** 🌵️ Shared authoring helpers of modeller m14 (succulents): ranked ids, organs as revolves on a surface point, pivots as the engine measures them, and the season document.
 *
 * @see ../kit/🟦️.ts — the season kit these build on
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Quaternion, Slug, Text, Vector2, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Part, PartStrokes, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { hashOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧫️tissue/🟦️.ts";
import { measureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧊️solids/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { SCALES, add, cross, facing, local, mul, unit, writeSeason, type Frame, type Plant, type Scale, type Vec } from "../kit/🟦️.ts";

/** 🔢️ Rounds to a tenth of a millimetre. */
export const q = (x: number): number => Math.round(x * 1e4) / 1e4;
/** 📌️ A rounded vector. */
export const v3 = (p: Vec): [number, number, number] => [q(p[0]), q(p[1]), q(p[2])];

/** 🥇️ `n` ids `prefix-001…` in the order the engine ranks them: the first stays longest when a share falls and comes first when it rises. */
export function ranked(prefix: string, n: number): Slug[] {
  return Array.from({ length: n }, (_, i) => `${prefix}-${String(i + 1).padStart(3, "0")}`).map((id) => [hashOf(id), id] as const).sort((a, b) => a[0] - b[0] || (a[1] < b[1] ? -1 : 1)).map(([, id]) => id);
}

/** 🗝️ An organ key per place, in the given order, such that the engine ranks the organs in that order. An organ of several solids (`word` absent) is named by bone and key, a lone solid `word-key` by its id. */
export function keyed(bones: readonly Slug[], word?: string): string[] {
  const free = new Set(Array.from({ length: Math.max(400, bones.length * 60) }, (_, i) => `k${String(i + 1).padStart(5, "0")}`));
  let last = -1;
  return bones.map((bone, i) => {
    let best: string | undefined;
    let least = Infinity;
    for (const key of free) {
      const hash = hashOf(word === undefined ? `${bone}\n${key}` : `${word}-${key}`);
      if (hash > last && hash < least) [best, least] = [key, hash];
    }
    if (best === undefined) throw new Error(`no key left for place ${i} of ${bones.length}`);
    free.delete(best);
    last = least;
    return best;
  });
}

/** 🌍️ A direction of a bone frame in the world. */
export const worldDir = (frame: Frame, d: Vec): Vec => add(mul(frame.u, d[0]), add(mul(frame.v, d[1]), mul(frame.w, d[2])));

/** 🧷️ A place on a plant: bone, point and unit direction in the frame of the bone. */
export type Spot = { readonly bone: Slug; readonly at: Vec; readonly dir: Vec };

/** 🎨️ Material, tone and role of a solid. */
export type Paint = { readonly material: Slug; readonly tone: number; readonly role?: "body" | "detail" };

/** 🧭️ The rotation that lays the own x axis of a solid along the direction of a spot. */
export const turned = (plant: Plant, spot: Spot, side?: Vec): Quaternion => facing(plant.frames[spot.bone]!, worldDir(plant.frames[spot.bone]!, spot.dir), side);

/** 🏺️ A solid of revolution about the direction of a spot, its profile [along, radius] scaled by `size`, standing on the spot. */
export function turnedSolid(plant: Plant, id: Slug, spot: Spot, profile: readonly Vector2[], size: number, paint: Paint): VolumeSolid {
  return { id, kind: "revolve", bone: spot.bone, material: paint.material, role: paint.role ?? "body", tone: paint.tone, axis: [1, 0, 0], origin: [0, 0, 0], profile: profile.map(([a, r]) => [q(a * size), q(r * size)] as Vector2), transform: { translation: v3(spot.at), rotation: turned(plant, spot) } };
}

/** 🥚️ An ellipsoid whose first semi-axis lies along the direction of a spot, centred `lift` along it. */
export function egg(plant: Plant, id: Slug, spot: Spot, radii: Vec, lift: number, paint: Paint, more: Partial<VolumeSolid> = {}): VolumeSolid {
  return { id, kind: "ellipsoid", bone: spot.bone, material: paint.material, role: paint.role ?? "body", tone: paint.tone, radii: v3(radii), transform: { translation: v3(add(spot.at, mul(spot.dir, lift))), rotation: turned(plant, spot) }, ...more } as VolumeSolid;
}

/** 📍️ The pivot the engine resizes a solid about. */
export const pivotOf = (plant: Plant, solid: VolumeSolid, pivot: "centre" | "base"): Vec => measureOf(solid, qualityOf(plant.asset))[pivot];

/** 🧩️ A part with strokes. */
export function partOf(id: Slug, title: Text, pivot: "centre" | "base", massKg: number, scales: Partial<Record<Scale, readonly VolumeSolid[]>>, decisions: Text, more: { readonly region?: Slug; readonly strokes?: Partial<Record<Scale, PartStrokes>> } = {}): Part {
  return { id, title, pivot, ...(more.region === undefined ? {} : { region: more.region }), massKg, scales: Object.fromEntries(SCALES.map((s) => [s, { body: scales[s] ?? [], ...(more.strokes?.[s] === undefined ? {} : { strokes: more.strokes[s] }) }])) as unknown as Part["scales"], decisions };
}

/** 🧮️ A unit vector square to `a`, turned by `angle` about it from the side that leans most to `hint`. */
export function around(a: Vec, angle: number, hint: Vec = [0, 1, 0]): Vec {
  const axis = unit(a);
  const k = hint[0] * axis[0] + hint[1] * axis[1] + hint[2] * axis[2];
  let side: Vec = [hint[0] - k * axis[0], hint[1] - k * axis[1], hint[2] - k * axis[2]];
  if (Math.hypot(...side) < 1e-6) side = Math.abs(axis[0]) < 0.9 ? [1, 0, 0] : [0, 0, 1];
  side = unit([side[0] - (side[0] * axis[0] + side[1] * axis[1] + side[2] * axis[2]) * axis[0], side[1] - (side[0] * axis[0] + side[1] * axis[1] + side[2] * axis[2]) * axis[1], side[2] - (side[0] * axis[0] + side[1] * axis[1] + side[2] * axis[2]) * axis[2]]);
  const other = cross(axis, side);
  return add(mul(side, Math.cos(angle)), mul(other, Math.sin(angle)));
}

/** 💾️ Writes the season to the catalog, or to `--out <file>` when given. */
export function save(plant: Plant, season: Season): void {
  const at = process.argv.indexOf("--out");
  const { path, bytes } = writeSeason(plant, season, at < 0 ? undefined : process.argv[at + 1]);
  console.log(`${path.split("/").slice(-3).join("/")} ${(bytes / 1024).toFixed(0)} kB, parts ${season.parts.map((p) => `${p.id}:${SCALES.map((s) => p.scales[`${s}`].body.length).join("/")}`).join(" ")}`);
}
/** 🖍️ What a material is to a style palette. */
export type Hue = "green" | "young" | "blue" | "dry" | "yellow" | "orange" | "red" | "white" | "brown" | "dark";
const PALETTES: Readonly<Record<"goofy" | "aquarell" | "manga" | "futuristic" | "retro", Readonly<Record<Hue, Slug>>>> = {
  goofy: { green: "grass", young: "grass", blue: "sky", dry: "sunflower", yellow: "sunflower", orange: "sunflower", red: "cherry", white: "cream", brown: "shade", dark: "ink" },
  aquarell: { green: "sap-green", young: "sap-green-pale", blue: "shadow-blue", dry: "yellow-ochre-pale", yellow: "yellow-ochre-pale", orange: "yellow-ochre", red: "alizarin", white: "paper", brown: "burnt-sienna", dark: "sepia" },
  manga: { green: "white", young: "white", blue: "tone-light", dry: "tone-light", yellow: "white", orange: "tone-light", red: "tone-dark", white: "white", brown: "tone-dark", dark: "black" },
  futuristic: { green: "holo", young: "cyan", blue: "visor", dry: "visor", yellow: "glow", orange: "magenta", red: "magenta", white: "glow", brown: "hull-lift", dark: "hull-deep" },
  retro: { green: "teal-flat", young: "teal", blue: "teal-flat", dry: "mustard", yellow: "mustard-flat", orange: "burnt-orange", red: "burnt-orange-flat", white: "cream", brown: "brown-black", dark: "brown-black" },
};

/** 🎭️ The swatches of the five styles for materials named by their hue. */
export const swatched = (hues: Readonly<Record<Slug, Hue>>): Season["swatches"] => Object.fromEntries(Object.entries(PALETTES).map(([style, palette]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, palette[hue]]))]));

/** 🗓️ The titles of the calendar stages of a plant, from its habitat file. */
export function stageTitles(plant: Plant): Readonly<Record<Slug, Text>> {
  const habitat = (JSON.parse(readFileSync(join(plant.folder, "🌱️habitat/🔣️.json"), "utf8")) as { habitat: { calendar: readonly { id: Slug; title: Text }[] } }).habitat;
  return Object.fromEntries(habitat.calendar.map((stage) => [stage.id, stage.title]));
}
export { local };
