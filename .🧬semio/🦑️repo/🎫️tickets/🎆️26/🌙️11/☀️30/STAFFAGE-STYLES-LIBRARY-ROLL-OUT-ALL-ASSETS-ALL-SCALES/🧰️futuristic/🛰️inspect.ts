/** 🛰️ Prints the realistic extents of one asset at one scale (per view, per bone, default pose and rest), the rest box of its realistic body and its rest frames: `<bun> ./🛰️inspect.ts <category/slug> <scale> [--frames] [--solids]`. */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { restBounds } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/📦️bounds/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const [folder, scaleText] = process.argv.slice(2);
const scale = Number(scaleText);
const f = (n: number) => n.toFixed(3);
const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder!, "🔣️.json"), "utf8")).asset;
console.log("=====", folder, `1:${scale}`, JSON.stringify(asset.dimensions), "default", asset.presentation.defaultPose, "poses", asset.poses.map((p: any) => p.id).join(","), "clips", (asset.clips ?? []).map((c: any) => c.id).join(","));
asset.poses.push({ ...structuredClone(asset.poses[0]), id: "rest-inspect", bones: {}, ground: undefined, contacts: undefined });
for (const pose of [asset.presentation.defaultPose, "rest-inspect"]) {
  const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: scale } } as never);
  console.log("pose", pose, "root", JSON.stringify(state.root));
  if (process.argv.includes("--frames")) for (const [id, b] of Object.entries(state.bones) as [string, any][]) console.log("  bone", id, "o", f(b.frame.o.x), f(b.frame.o.y), f(b.frame.o.z), "u", f(b.frame.u.x), f(b.frame.u.y), f(b.frame.u.z), "v", f(b.frame.v.x), f(b.frame.v.y), f(b.frame.v.z), "tip", f(b.tip.x), f(b.tip.y), f(b.tip.z ?? 0));
  for (const view of ["elevation", "front", "plan"] as const) {
    const all = [Infinity, Infinity, -Infinity, -Infinity];
    const per: Record<string, number[]> = {};
    for (const e of state.shapes[view]) {
      if (e.shape.role === "ground") continue;
      const q = (per[`${e.shape.bone}/${e.shape.id}`] ??= [Infinity, Infinity, -Infinity, -Infinity]);
      for (const ring of e.rings) for (const p of ring) for (const b of [all, q]) { b[0] = Math.min(b[0]!, p.x); b[1] = Math.min(b[1]!, p.y); b[2] = Math.max(b[2]!, p.x); b[3] = Math.max(b[3]!, p.y); }
    }
    console.log(" ", view, "bbox", all.map(f).join(" "), "size", f(all[2]! - all[0]!), f(all[3]! - all[1]!));
    if (pose !== "rest-inspect" || process.argv.includes("--rest-shapes")) for (const [id, q] of Object.entries(per)) console.log("     ", id, q.map(f).join(" "));
  }
}
const body = asset.volumes[String(scale)].body;
console.log("3D rest box", JSON.stringify(restBounds(asset, body, scale)));
if (process.argv.includes("--solids")) for (const s of body) console.log("  ", JSON.stringify(s).slice(0, 420));
