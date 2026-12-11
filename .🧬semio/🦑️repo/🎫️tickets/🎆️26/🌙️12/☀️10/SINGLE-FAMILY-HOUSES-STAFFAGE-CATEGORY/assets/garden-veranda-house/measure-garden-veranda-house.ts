/** 📐 Prints the measured outer area of every thermal region of the candidate at one scale (the numbers of `measureVolumes` of the catalog validator), so the author script can state `areaM2` from the model.
 *
 * `bun measure-garden-veranda-house.ts <scale>` */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const scale = Number(process.argv[2] ?? 50);
const rules = (process.argv[3] ?? "volumes-thermal-coverage").split(",");
for (const m of measureVolumes(asset as never, { scale, rules } as never) as readonly { name: string; value: number; limit: number; ok: boolean }[]) console.log(m.ok ? " " : "!", m.name, Number(m.value.toFixed(4)), m.limit > 1e300 ? "" : m.limit);
