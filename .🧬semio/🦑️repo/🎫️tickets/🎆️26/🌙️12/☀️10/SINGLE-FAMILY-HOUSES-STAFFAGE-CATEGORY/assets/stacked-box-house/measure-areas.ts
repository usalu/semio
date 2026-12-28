/** 📏️ Prints measurements of `measureVolumes` of the catalog validator for the candidate: by default the outer area of every thermal region at the given scales, so the author script states `areaM2` from the model; with rules, every measurement of those rules.
 *
 * `bun measure-areas.ts [scales] [rules]` */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const rules = process.argv[3]?.split(",");
for (const scale of (process.argv[2] ?? "50,100,200,500").split(",").map(Number))
  for (const m of measureVolumes(asset as never, { scale, rules: rules ?? ["volumes-thermal-coverage"] } as never) as readonly { name: string; value: number; limit: number; ok: boolean }[])
    if (rules !== undefined || m.name.startsWith("info:outerAreaM2") || m.name.startsWith("areaDeviation")) console.log(scale, m.ok ? " " : "!", m.name, Number(m.value.toFixed(3)), m.limit > 1e300 ? "" : m.limit);
