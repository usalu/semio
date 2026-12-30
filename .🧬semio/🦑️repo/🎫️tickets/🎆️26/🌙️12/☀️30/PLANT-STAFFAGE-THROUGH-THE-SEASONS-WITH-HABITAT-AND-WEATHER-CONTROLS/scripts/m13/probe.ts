/** 🧪️ Counts the solids of every part and tissue a state shows at a scale, and prints the world box of the shown part solids.
 *
 * `node probe.ts <asset> <stage> [progress] [scale]`
 */
import { readFileSync } from "node:fs";
import { seasonedAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🟦️.ts";
import { readPlant, extentAlong, type Vec } from "../kit/🟦️.ts";
const [id, stage, progress = "0.5", scale = "50"] = process.argv.slice(2);
const plant = readPlant(id!, { wood: [], foliage: [] });
const season = JSON.parse(readFileSync(`${import.meta.dirname}/../../🗑️generated/m13/${id}.json`, "utf8")).season;
const made = seasonedAsset(plant.asset, season, { stage: stage!, progress: Number(progress), snow: 0, drought: 0, frost: 0 });
const body = (made.volumes[scale as "50"] as { body: { id: string; material: string }[] }).body;
const own = new Set((plant.asset.volumes[scale as "50"] as { body: { id: string }[] }).body.map((s) => s.id));
const count = new Map<string, number>();
for (const s of body) { const k = `${own.has(s.id) ? "asset" : "part"} ${s.id.split("-").slice(0, 2).join("-")} ${s.material}`; count.set(k, (count.get(k) ?? 0) + 1); }
console.log(body.length, [...count].filter(([k]) => k.startsWith("part")).map(([k, n]) => `${k}×${n}`).join(" | "));
const shapes = (made.representations[scale as "50"] as { geometry: { elevation: { id: string; kind: string; of?: string[] }[] } }).geometry.elevation;
console.log("season shapes", shapes.filter((s) => s.id.startsWith("season")).map((s) => `${s.id}:${s.of?.length}`).join(" ").slice(0, 600));
