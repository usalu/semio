/** 📏️ Prints the product's volume measurements of the candidate document next to this file: `bun measure-hillside-badminton-house.ts <scale> <rule,rule> [filter]`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [scale, rules, filter] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const out = measureVolumes(asset as never, { scale: Number(scale), rules: rules!.split(",").map((rule) => (rule.startsWith("volumes-") ? rule : `volumes-${rule}`)) } as never);
for (const m of out as readonly Record<string, unknown>[]) {
  const line = JSON.stringify(m);
  if (filter === undefined || line.includes(filter)) console.log(line.slice(0, 400));
}
