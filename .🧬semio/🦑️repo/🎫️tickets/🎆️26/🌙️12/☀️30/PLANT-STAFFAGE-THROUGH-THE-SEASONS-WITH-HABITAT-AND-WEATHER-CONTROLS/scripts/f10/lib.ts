/** 🧭️ Helpers of finisher f10: the solids of one material over the asset and its five renditions, so that a tissue can name them whole in every style.
 *
 * @see ../kit/🟦️.ts — plant and frames
 * @see ../m15/lib.ts — `shellOf`
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { SCALES, STAFFAGE, type Plant } from "../kit/🟦️.ts";
import { shellOf } from "../m15/lib.ts";

/** 🎭️ The styles a plant is rendered in. */
export const STYLES = ["aquarell", "manga", "goofy", "retro", "futuristic"] as const;

/** 📚️ Every body solid of the asset and of its renditions at every scale. */
export function everySolid(plant: Plant): VolumeSolid[] {
  const volumes = [plant.asset.volumes, ...STYLES.map((style) => JSON.parse(readFileSync(join(STAFFAGE, "🗂️catalog/🌳️vegetation", plant.id, "🎭️styles", style, "🔣️.json"), "utf8")).rendition.volumes)] as Record<string, { body?: VolumeSolid[] }>[];
  return volumes.flatMap((volume) => SCALES.flatMap((s) => volume[`${s}`]?.body ?? []));
}

/** 📏️ The mean height of the mesh of a solid at rest, metres. */
export function heightOf(plant: Plant, solid: VolumeSolid): number {
  const v = shellOf(plant, [solid]).v;
  return v.reduce((sum, p) => sum + p[1], 0) / v.length;
}

/** ✂️ The ids (whole, ending in `$`) of the solids of `material` in asset and renditions, split by `first`: an id belongs to the first list only when every solid of that id passes. */
export function split(plant: Plant, material: string, first: (solid: VolumeSolid) => boolean): readonly [string[], string[]] {
  const verdict = new Map<string, boolean>();
  for (const solid of everySolid(plant)) if (solid.material === material) verdict.set(solid.id, (verdict.get(solid.id) ?? true) && first(solid));
  const ids = (pass: boolean): string[] => [...verdict].filter(([, v]) => v === pass).map(([id]) => `${id}$`);
  return [ids(true), ids(false)];
}

/** 🗃️ The ids (whole, ending in `$`) of the solids of `material` in asset and renditions by the class `classify` gives each; an id whose solids disagree goes to `rest`. */
export function classes<K extends string>(plant: Plant, material: string, classify: (solid: VolumeSolid) => K, rest: K): Record<K, string[]> {
  const verdict = new Map<string, K>();
  for (const solid of everySolid(plant)) if (solid.material === material) {
    const [now, before] = [classify(solid), verdict.get(solid.id)];
    verdict.set(solid.id, before === undefined || before === now ? now : rest);
  }
  const out = {} as Record<K, string[]>;
  for (const [id, k] of verdict) (out[k] ??= []).push(`${id}$`);
  return out;
}
