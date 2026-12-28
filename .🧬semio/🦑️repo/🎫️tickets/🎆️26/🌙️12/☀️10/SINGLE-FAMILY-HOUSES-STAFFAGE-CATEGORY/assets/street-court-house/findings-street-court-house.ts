/** 🔦 Prints the findings of the named volume rules of the candidate at one scale in full: `bun findings-street-court-house.ts <scale> <rules>` (rules without the `volumes-` prefix, comma separated). */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { checkVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [scale, rules] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const findings = checkVolumes(asset as never, { scale: Number(scale), rules: rules!.split(",").map((r) => `volumes-${r}`) } as never) as readonly { rule: string; path: string; message: { en: string } | string }[];
for (const f of findings) console.log(f.rule, f.path, typeof f.message === "string" ? f.message : f.message.en);
console.log(findings.length, "findings");
