/** 📐️ Prints the measurements of the product's volume rules for the candidate document of this folder: `bun measure-corner-football-house.ts <scale> <rule,…> [name filter]`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [scale, rules, filter] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
for (const m of measureVolumes(asset, { scale: Number(scale) as never, rules: (rules ?? "thermal-coverage").split(",").map((rule) => `volumes-${rule}`) as never }) as readonly { readonly name: string; readonly value: number; readonly limit: number; readonly ok: boolean }[])
  if (filter === undefined || m.name.includes(filter)) console.log(m.ok ? " " : "!", m.name, Number(m.value.toFixed(4)), m.limit > 1e300 ? "" : Number(m.limit.toFixed(4)));
