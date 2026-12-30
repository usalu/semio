/** 🎯️ How far the places of {@link spots} lie from the engine's own meshes: `node spotcheck.ts <asset> <scale>`. */
import { readPlant, STAFFAGE } from "../kit/🟦️.ts";
import { spots } from "./conifer.ts";
const { worldMeshes, pointTriangle2 } = await import(`${STAFFAGE}/🔨️modules/🍂️season/🧲️attachment/🟦️.ts`);
const [asset, scale] = process.argv.slice(2);
const plant = readPlant(asset!);
const volume = plant.asset.volumes[scale as "50"];
const body = volume.status === "authored" ? volume.body.flatMap((s) => worldMeshes(plant.asset, s)) : [];
const sites = spots(plant, Number(scale) as 50, { seed: "top", perM2: 2, most: 60 });
let worst = 0;
for (const site of sites) {
  let best = Infinity;
  for (const other of body) if (other.id === site.solid) for (const [a, b, c] of other.triangles) best = Math.min(best, Math.sqrt(pointTriangle2(site.p, a, b, c)));
  if (best > 0.005) console.log(site.key, site.solid, best.toFixed(3), site.normal.map((x) => x.toFixed(2)).join(","));
  worst = Math.max(worst, best);
}
console.log(sites.length, "spots, worst", worst.toFixed(4));
