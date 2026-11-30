/** 🧭️ Prints the rest frame (origin, axis, normal, lateral) of every bone of the approval assets: bun ./🧰️futuristic-volumes-frames.ts [asset…] */
import fs from "node:fs";
import path from "node:path";
import { restFrames } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const FOLDERS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const wanted = process.argv.slice(2);
const f = (n: number) => n.toFixed(4);
for (const folder of FOLDERS) {
  if (wanted.length > 0 && !wanted.some((w) => folder.endsWith(w))) continue;
  const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
  console.log("=====", folder);
  for (const [id, solved] of Object.entries(restFrames(asset.rig))) {
    const { o, u, v, w } = solved.frame;
    const bone = asset.rig.bones.find((b: { id: string }) => b.id === id);
    console.log(id.padEnd(22), "o", o.map(f).join(" "), "u", u.map(f).join(" "), "v", v.map(f).join(" "), "w", w.map(f).join(" "), "L", bone.lengthM);
  }
}
