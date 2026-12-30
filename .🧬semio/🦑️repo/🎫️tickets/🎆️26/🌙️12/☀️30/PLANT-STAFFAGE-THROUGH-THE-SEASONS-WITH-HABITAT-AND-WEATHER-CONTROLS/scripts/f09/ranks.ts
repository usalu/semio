/** 🥇️ Prints the organs of a part of a season file in the order a rising share shows them: ranks.ts <asset> <part> [scale] */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { STAFFAGE } from "../kit/🟦️.ts";
import { organsOf, ranksOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧫️tissue/🟦️.ts";
const [asset, partId, scale = "50"] = process.argv.slice(2);
const season = JSON.parse(readFileSync(join(STAFFAGE, "🗂️catalog/🌳️vegetation", asset!, "🍂️season/🔣️.json"), "utf8")).season;
const organs = organsOf(season.parts.find((p: { id: string }) => p.id === partId).scales[scale].body);
const ranks = ranksOf(organs.map((organ) => organ.name));
console.log([...organs].sort((a, b) => ranks.get(a.name)! - ranks.get(b.name)!).map((organ) => `${ranks.get(organ.name)!.toFixed(3)} ${organ.solids.map((s: { id: string }) => s.id.replace(/-k\d+$/u, "")).slice(0, 3).join("+")}(${organ.solids.length})`).join("\n"));
