/** 🗓️ What the scripts of modeller m13 read besides the plant: the stage titles of the habitat calendar.
 *
 * @see ../kit/🟦️.ts — `STAFFAGE`
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Slug, Text } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { STAFFAGE } from "../kit/🟦️.ts";

/** 🏷️ The title of every calendar stage of a plant, by stage id. */
export const calendarTitles = (asset: string): Record<string, Text> => Object.fromEntries((JSON.parse(readFileSync(join(STAFFAGE, "🗂️catalog/🌳️vegetation", asset, "🌱️habitat/🔣️.json"), "utf8")) as { habitat: { calendar: { id: string; title: Text }[] } }).habitat.calendar.map((s) => [s.id, s.title]));

/** 🎭️ The swatches of a season: for every style the swatch most solids of each material of the plant wear in its rendition at 1:50, and the swatches named for the seasonal materials. */
export function swatchesOf(asset: string, materials: readonly Slug[], seasonal: Readonly<Record<string, Readonly<Record<Slug, Slug>>>>): Record<string, Record<Slug, Slug>> {
  return Object.fromEntries(Object.entries(seasonal).map(([style, named]) => {
    const rendition = (JSON.parse(readFileSync(join(STAFFAGE, "🗂️catalog/🌳️vegetation", asset, "🎭️styles", style, "🔣️.json"), "utf8")) as { rendition: { volumes: Record<string, { body: { material: Slug; swatch: Slug }[] }> } }).rendition;
    const body = (rendition.volumes["50"] ?? Object.values(rendition.volumes)[0]!).body;
    const own = materials.flatMap((material) => {
      const counts = new Map<Slug, number>();
      for (const solid of body) if (solid.material === material) counts.set(solid.swatch, (counts.get(solid.swatch) ?? 0) + 1);
      const most = [...counts].sort((a, b) => b[1] - a[1])[0]?.[0];
      return most === undefined ? [] : [[material, most] as const];
    });
    return [style, { ...Object.fromEntries(own), ...named }];
  }));
}
