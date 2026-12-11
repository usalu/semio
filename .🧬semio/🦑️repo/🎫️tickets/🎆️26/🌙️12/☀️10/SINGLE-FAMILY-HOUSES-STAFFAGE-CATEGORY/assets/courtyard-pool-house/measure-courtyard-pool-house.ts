/** 📏️ Prints the measurements of the product's measured volume rules for one candidate document of the courtyard pool house: `bun measure-courtyard-pool-house.ts <file> <scale> [rules] [filter]`. */
import { readFileSync } from "node:fs";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [file, scale, rules, filter] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const options = { scale: Number(scale), ...(rules === undefined || rules === "all" ? {} : { rules: rules.split(",").map((rule) => (rule.startsWith("volumes-") ? rule : `volumes-${rule}`)) }) };
for (const m of measureVolumes(asset as never, options as never) as readonly Record<string, unknown>[]) {
  const line = JSON.stringify(m);
  if (filter === undefined || line.includes(filter)) console.log(line.slice(0, 400));
}
