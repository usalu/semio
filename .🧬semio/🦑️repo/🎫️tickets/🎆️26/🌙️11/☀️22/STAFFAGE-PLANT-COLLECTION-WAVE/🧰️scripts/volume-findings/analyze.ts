/** 🔬 Cross-scale numbers of plants: per asset, scale and view the IoU, boundary distance p95 and its limit, the 2D drawings' own agreement and the union-volume band. Usage: bun analyze.ts <slug>|--file <asset json> [--rules a,b] -> JSON lines on stdout.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { measureVolumes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? args[1]! : `${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${args[0]}/🔣️.json`;
const rulesAt = args.indexOf("--rules");
const rules = (rulesAt >= 0 ? args[rulesAt + 1]!.split(",") : ["cross-scale"]).map((rule) => `volumes-${rule}`);
const asset = JSON.parse(readFileSync(file, "utf8")).asset;
for (const m of measureVolumes(asset as never, { rules } as never) as readonly Record<string, unknown>[]) process.stdout.write(`${JSON.stringify({ id: asset.id, rule: m.rule, scale: m.scale, list: m.list, name: m.name, value: m.value, limit: m.limit, bound: m.bound, ok: m.ok })}\n`);
