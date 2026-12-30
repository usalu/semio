/** 🔬️ Prints the rest frames of the bones and the world boxes of the body solids of a plant at a scale: `node probe.ts <asset> <scale> [id-prefix]`. */
import { readFileSync } from "node:fs";
import { restFrames } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { worldMeshes } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧲️attachment/🟦️.ts";
const [id, scale, prefix = ""] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(`/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/${id}/🔣️.json`, "utf8")).asset;
const f = (n: number[]) => n.map((x) => x.toFixed(3)).join(",");
if (prefix === "") for (const [bone, solved] of Object.entries(restFrames(asset.rig))) console.log(bone, "o", f((solved as any).frame.o), "u", f((solved as any).frame.u), "v", f((solved as any).frame.v), "w", f((solved as any).frame.w));
for (const solid of asset.volumes[scale!].body) {
  if (!solid.id.startsWith(prefix)) continue;
  for (const mesh of worldMeshes(asset, solid)) console.log(solid.id.padEnd(22), solid.bone.padEnd(12), solid.kind.padEnd(10), solid.material.padEnd(16), solid.role, solid.tone, "lo", f(mesh.lo), "hi", f(mesh.hi), mesh.points.length, solid.slender ? "slender" : "", solid.sheet ? "sheet" : "");
}
