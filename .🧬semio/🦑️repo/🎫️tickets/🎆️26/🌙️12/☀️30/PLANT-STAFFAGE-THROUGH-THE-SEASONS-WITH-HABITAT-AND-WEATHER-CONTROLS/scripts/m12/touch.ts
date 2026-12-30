/** 🤝️ Asks the attachment rule of the season check about single part solids: `node touch.ts <asset> <json> <scale> <host id> <organ id>` prints the boxes of both meshes and whether they touch. */
import { readFileSync } from "node:fs";
import { touches, worldMeshes } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧲️attachment/🟦️.ts";
import { readPlant } from "../kit/🟦️.ts";
const [asset, file, scale, hostId, organId] = process.argv.slice(2);
const plant = readPlant(asset!);
const season = JSON.parse(readFileSync(file!, "utf8")).season;
const volume = plant.asset.volumes[scale as "50"];
const all = [...(volume.status === "authored" ? volume.body : []), ...season.parts.flatMap((p: any) => p.scales[scale!].body)];
const [host, organ] = [all.find((s: any) => s.id === hostId), all.find((s: any) => s.id === organId)];
const [a, b] = [worldMeshes(plant.asset, host), worldMeshes(plant.asset, organ)];
const f = (v: readonly number[]) => v.map((x) => x.toFixed(3)).join(",");
console.log(hostId, a.length, "copies", f(a[0]!.lo), f(a[0]!.hi), a[0]!.points.length, "points");
console.log(organId, b.length, "copies", f(b[0]!.lo), f(b[0]!.hi), b[0]!.points.length, "points");
for (const gap of [0.01, 0.02, 0.05]) console.log("gap", gap, a.some((x) => b.some((y) => touches(y, x, gap))));
