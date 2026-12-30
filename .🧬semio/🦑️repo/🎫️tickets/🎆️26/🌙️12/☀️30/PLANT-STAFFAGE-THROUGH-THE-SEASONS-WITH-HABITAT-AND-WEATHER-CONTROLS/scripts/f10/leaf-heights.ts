/** 📐️ Heights of the leaf solids of an asset and its five renditions: `node leaf-heights.ts <asset> <leaf-material>` prints id, scale and mean height per source. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { readPlant, SCALES, STAFFAGE } from "../kit/🟦️.ts";
import { shellOf } from "../m15/lib.ts";
const [id, material] = process.argv.slice(2) as [string, string];
const plant = readPlant(id, {});
const sources: Record<string, any> = { asset: plant.asset.volumes };
for (const style of ["aquarell", "manga", "goofy", "retro", "futuristic"]) sources[style] = JSON.parse(readFileSync(join(STAFFAGE, "🗂️catalog/🌳️vegetation", id, "🎭️styles", style, "🔣️.json"), "utf8")).rendition.volumes;
for (const [name, volumes] of Object.entries(sources)) for (const s of SCALES) {
  const rows = (volumes[`${s}`].body as any[]).filter((x) => x.material === material).map((x) => { const v = shellOf(plant, [x]).v; return `${x.id}:${(v.reduce((sum, p) => sum + p[1], 0) / v.length).toFixed(2)}`; });
  console.log(name, s, rows.join(" "));
}
