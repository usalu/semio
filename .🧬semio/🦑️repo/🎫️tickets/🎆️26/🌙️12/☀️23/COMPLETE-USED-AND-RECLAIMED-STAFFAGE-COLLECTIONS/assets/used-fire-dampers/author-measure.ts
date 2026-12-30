/** 📐️ Prints the product's measured thermal outer areas of the candidate next to this file: `bun author-measure.ts <scale>`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
for (const m of measureVolumes(asset as never, { scale: Number(process.argv[2]), rules: ["volumes-thermal-coverage"] } as never) as readonly { name: string; value: number; limit?: number; ok?: boolean }[]) console.log(`[DEBUG] ${m.name} ${m.value} ${m.limit ?? ""} ${m.ok ?? ""}`);
