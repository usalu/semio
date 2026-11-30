/** 🛰️ Prints the rest frames and the realistic 1:50 extents of the approval assets (futuristic modelling aid): `repo ./🧰️futuristic-inspect.ts [asset…] [--rest] [--bones]`. */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const ASSETS = ["👤️humans/standing-adult", "🌳️vegetation/apple-tree", "🐕️animals/domestic-cat", "🛋️furniture/cafe-chair", "🚜️vehicles/city-car", "🪑️objects/street-lamp"];
const wanted = process.argv.slice(2).filter((a) => !a.startsWith("--"));
const f = (n: number) => n.toFixed(3);
for (const a of ASSETS) {
  if (wanted.length > 0 && !wanted.some((w) => a.includes(w))) continue;
  const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, a, "🔣️.json"), "utf8")).asset;
  console.log("=====", a, JSON.stringify(asset.dimensions), JSON.stringify(asset.presentation));
  if (process.argv.includes("--rest")) asset.poses.push({ ...structuredClone(asset.poses[0]), id: "rest-inspect", bones: {}, ground: undefined, contacts: undefined });
  for (const pose of [process.argv.includes("--rest") ? "rest-inspect" : asset.presentation.defaultPose]) {
    const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: 50 } } as never);
    console.log("pose", pose, "root", JSON.stringify(state.root));
    for (const [id, b] of Object.entries(state.bones) as [string, any][]) console.log("  bone", id, "o", f(b.frame.o.x), f(b.frame.o.y), f(b.frame.o.z), "u", f(b.frame.u.x), f(b.frame.u.y), f(b.frame.u.z), "v", f(b.frame.v.x), f(b.frame.v.y), f(b.frame.v.z), "tip", f(b.tip.x), f(b.tip.y), f(b.tip.z ?? 0));
    for (const view of ["elevation", "front", "plan"] as const) {
      let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
      const per: Record<string, number[]> = {};
      for (const e of state.shapes[view]) {
        if (e.shape.role === "ground") continue;
        const q = (per[e.shape.bone] ??= [Infinity, Infinity, -Infinity, -Infinity]);
        for (const ring of e.rings) for (const p of ring) { x0 = Math.min(x0, p.x); y0 = Math.min(y0, p.y); x1 = Math.max(x1, p.x); y1 = Math.max(y1, p.y); q[0] = Math.min(q[0]!, p.x); q[1] = Math.min(q[1]!, p.y); q[2] = Math.max(q[2]!, p.x); q[3] = Math.max(q[3]!, p.y); }
      }
      console.log(" ", view, "bbox", f(x0), f(y0), f(x1), f(y1), "size", f(x1 - x0), f(y1 - y0));
      if (process.argv.includes("--bones")) for (const [id, q] of Object.entries(per)) console.log("     ", id, q.map(f).join(" "));
    }
  }
}
