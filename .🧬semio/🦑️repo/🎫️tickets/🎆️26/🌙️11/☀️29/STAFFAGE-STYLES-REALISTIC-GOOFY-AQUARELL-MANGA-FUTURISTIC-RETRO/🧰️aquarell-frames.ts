/** 🦴 Dumps the rest frames of the approval assets (planar affine of the side elevation and the 3D frame per bone) for the aquarell authoring script: repo ./🧰️aquarell-frames.ts <out.json> */
import { readFileSync, writeFileSync } from "node:fs";
import { restFrames, solveRig } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const CATALOG = new URL("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/", import.meta.url);
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const out: Record<string, unknown> = {};
for (const path of ASSETS) {
  const asset = JSON.parse(readFileSync(new URL(`${path}/🔣️.json`, CATALOG), "utf8")).asset;
  const planar = solveRig(asset.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  const spatial = restFrames(asset.rig);
  out[asset.id] = Object.fromEntries(asset.rig.bones.map((bone: { id: string; lengthM: number }) => [bone.id, { affine: planar[bone.id], frame: spatial[bone.id]!.frame, lengthM: bone.lengthM }]));
}
writeFileSync(process.argv[2]!, JSON.stringify(out));
