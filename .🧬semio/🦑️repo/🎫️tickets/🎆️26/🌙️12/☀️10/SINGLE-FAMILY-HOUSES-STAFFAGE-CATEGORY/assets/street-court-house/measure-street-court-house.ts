/** 📏 Prints the measurements of the volume rules of a candidate: `bun measure-street-court-house.ts <file> <scale> <rules> [filter]`. */
import { readFileSync } from "node:fs";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [file, scale, rules, filter = ""] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
for (const m of measureVolumes(asset as never, { scale: Number(scale), rules: rules!.split(",").map((r) => `volumes-${r}`) } as never) as readonly { name: string; value: number; limit: number; scale: number }[]) if (m.name.includes(filter)) console.log(m.scale, m.name, Number(m.value.toFixed(3)), m.limit > 1e300 ? "" : m.limit);
