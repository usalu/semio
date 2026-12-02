/** 🛰️ Prints the rest frames and the realistic extents per bone of one asset at one scale (futuristic modelling aid): `bun 🛰️extents-b.ts <category/slug> <scale> [--pose id] [--frames]`. */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const [folder, scale] = process.argv.slice(2);
const flag = (name: string) => (process.argv.includes(name) ? process.argv[process.argv.indexOf(name) + 1] : undefined);
const f = (n: number) => n.toFixed(3);
const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder!, "🔣️.json"), "utf8")).asset;
console.log("=====", folder, JSON.stringify(asset.dimensions), JSON.stringify(asset.presentation));
if (process.argv.includes("--frames")) for (const [id, solved] of Object.entries(restFrames(asset.rig)) as [string, any][]) {
  const { o, u, v, w } = solved.frame;
  const bone = asset.rig.bones.find((b: { id: string }) => b.id === id);
  if (/(index|middle|ring|little|thumb)-/u.test(id) && !/-(proximal|metacarpal)-/u.test(id)) continue;
  console.log(id.padEnd(22), "o", o.map(f).join(" "), "u", u.map(f).join(" "), "v", v.map(f).join(" "), "w", w.map(f).join(" "), "L", bone.lengthM, "parent", bone.parent);
}
asset.poses.push({ ...structuredClone(asset.poses[0]), id: "rest-inspect", bones: {}, ground: undefined, contacts: undefined });
const pose = flag("--pose") ?? "rest-inspect";
const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
console.log("pose", pose, "scale", scale, "root", JSON.stringify(state.root));
for (const view of ["elevation", "front", "plan"] as const) {
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
  const per: Record<string, number[]> = {};
  for (const e of state.shapes[view]) {
    if (e.shape.role === "ground") continue;
    const q = (per[e.shape.bone] ??= [Infinity, Infinity, -Infinity, -Infinity]);
    for (const ring of e.rings) for (const p of ring) { x0 = Math.min(x0, p.x); y0 = Math.min(y0, p.y); x1 = Math.max(x1, p.x); y1 = Math.max(y1, p.y); q[0] = Math.min(q[0]!, p.x); q[1] = Math.min(q[1]!, p.y); q[2] = Math.max(q[2]!, p.x); q[3] = Math.max(q[3]!, p.y); }
  }
  console.log(" ", view, "bbox", f(x0), f(y0), f(x1), f(y1), "size", f(x1 - x0), f(y1 - y0));
  for (const [id, q] of Object.entries(per)) if (!/(index|middle|ring|little|thumb)-/u.test(id)) console.log("     ", id.padEnd(18), q.map(f).join(" "));
}
