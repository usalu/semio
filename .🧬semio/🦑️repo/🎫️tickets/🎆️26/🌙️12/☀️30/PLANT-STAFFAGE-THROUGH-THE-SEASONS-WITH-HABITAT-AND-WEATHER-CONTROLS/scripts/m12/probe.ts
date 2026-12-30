/** 🔬️ Where named part solids of a season file lie against the crown masses: `node probe.ts <asset> <json> <scale> <id,…>`. */
import { readFileSync } from "node:fs";
import { depthIn, readPlant, world, type Vec } from "../kit/🟦️.ts";
const [asset, file, scale, ids] = process.argv.slice(2);
const plant = readPlant(asset!, { foliage: JSON.parse(process.argv[6] ?? "null") ?? undefined });
const season = JSON.parse(readFileSync(file!, "utf8")).season;
for (const part of season.parts) for (const solid of part.scales[scale!].body) if (ids!.split(",").includes(solid.id)) {
  const p = world(plant.frames[solid.bone]!, solid.transform.translation as Vec);
  const near = plant.levels[Number(scale) as 50].masses.map((m) => ({ id: m.id, d: depthIn(m, p) })).sort((a, b) => Math.abs(a.d - 1) - Math.abs(b.d - 1)).slice(0, 3);
  console.log(solid.id, solid.bone, p.map((x) => x.toFixed(3)).join(","), JSON.stringify(near));
}
