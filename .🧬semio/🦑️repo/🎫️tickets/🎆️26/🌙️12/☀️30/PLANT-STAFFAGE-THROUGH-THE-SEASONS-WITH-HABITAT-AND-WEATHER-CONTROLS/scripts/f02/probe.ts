/** 🔎️ Probe of a plant: `node probe.ts <asset>` prints per scale the solids by material and kind, the crown masses with their sizes and the wood ids. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { readPlant, SCALES, STAFFAGE } from "../kit/🟦️.ts";
const id = process.argv[2]!;
const plant = readPlant(id);
const asset = JSON.parse(readFileSync(join(STAFFAGE, "🗂️catalog/🌳️vegetation", id, "🔣️.json"), "utf8")).asset;
console.log("dims", JSON.stringify(asset.dimensions), "crown", JSON.stringify(plant.crown), "poses", Object.keys(asset.poses ?? {}).join(","), "default", asset.presentation?.defaultPose);
console.log("materials", asset.materials.map((m: any) => m.id).join(", "));
console.log("regions", JSON.stringify((asset.thermal?.regions ?? []).map((r: any) => [r.id, r.kind, r.materials])));
for (const s of SCALES) {
  const body = asset.volumes[`${s}`].body ?? [];
  const by: Record<string, number> = {};
  for (const b of body) { const k = `${b.material}/${b.kind}/${b.id.replace(/[-0-9]+$/u, "").replace(/-[a-z0-9]*\d[a-z0-9]*$/u, "")}`; by[k] = (by[k] ?? 0) + 1; }
  console.log(`1:${s}`, body.length, JSON.stringify(by));
  const L = plant.levels[s];
  const r = L.masses.map((m) => Math.max(...m.radii)).sort((a, b) => a - b);
  console.log("  masses", L.masses.length, "radius min/med/max", r[0]?.toFixed(2), r[r.length >> 1]?.toFixed(2), r.at(-1)?.toFixed(2), "wood", L.wood.length);
}
if (process.argv[3]) { const body = asset.volumes["50"].body; for (const b of body.filter((b: any) => b.material.includes(process.argv[3]!)).slice(0, 6)) console.log(JSON.stringify(b).slice(0, 400)); }
