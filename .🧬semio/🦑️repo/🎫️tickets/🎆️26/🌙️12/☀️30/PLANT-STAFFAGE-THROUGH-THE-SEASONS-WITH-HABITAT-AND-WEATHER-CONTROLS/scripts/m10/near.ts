/** 📏️ The distance of the vertices of draft part solids to the authored body, with the engine's own meshes: `node near.ts <asset> <scale> <id>…`. */
import { readFileSync } from "node:fs";
import { readPlant, STAFFAGE } from "../kit/🟦️.ts";
const { worldMeshes, pointTriangle2 } = await import(`${STAFFAGE}/🔨️modules/🍂️season/🧲️attachment/🟦️.ts`);
const [asset, scale, ...ids] = process.argv.slice(2);
const plant = readPlant(asset!);
const season = JSON.parse(readFileSync(`${import.meta.dirname}/../../🗑️generated/m10/${asset}.json`, "utf8")).season;
const volume = plant.asset.volumes[scale as "50"];
const body = volume.status === "authored" ? volume.body.flatMap((s) => worldMeshes(plant.asset, s)) : [];
for (const part of season.parts) for (const solid of part.scales[scale!].body) if (ids.includes(solid.id)) {
  const meshes = worldMeshes(plant.asset, solid);
  let best = { d: Infinity, id: "" };
  for (const mesh of meshes) for (const p of mesh.points) for (const other of body) for (const [a, b, c] of other.triangles) { const d = Math.sqrt(pointTriangle2(p, a, b, c)); if (d < best.d) best = { d, id: other.id }; }
  console.log(solid.id, "nearest", best.d.toFixed(4), best.id, "points", meshes[0].points.length, "first", meshes[0].points[0].map((x: number) => x.toFixed(3)).join(","));
}
