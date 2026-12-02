/** 🛰️ The modelling brief of one asset in one screen: materials, poses, rest frames of the bones that carry realistic geometry, the realistic extents per bone (rest pose, 1:50, elevation and front) and the view boxes of every scale (default pose and rest): `sh ./🧰️run.sh ./🛰️brief-a.ts <category/slug>`. */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const folder = process.argv[2]!;
const f = (n: number) => n.toFixed(3);
const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder, "🔣️.json"), "utf8")).asset;
console.log("=====", folder, JSON.stringify(asset.dimensions), "\nmaterials", asset.materials.map((m: any) => m.id).join(" "), "\ndefault", asset.presentation.defaultPose, "poses", asset.poses.map((p: any) => p.id).join(" "), "clips", (asset.clips ?? []).map((c: any) => c.id).join(" "));
asset.poses.push({ ...structuredClone(asset.poses[0]), id: "rest-inspect", bones: {}, ground: undefined, contacts: undefined });
const small = /^(index|middle|ring|little|thumb)-/u;
for (const [scale, representation] of Object.entries(asset.representations) as [string, any][]) {
  if (representation.status !== "authored") { console.log(`1:${scale} unavailable`); continue; }
  const used = new Set<string>(Object.values(representation.geometry).flatMap((shapes: any) => shapes.map((s: any) => s.bone)));
  for (const pose of [asset.presentation.defaultPose, "rest-inspect"]) {
    const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
    const line: string[] = [];
    const per: Record<string, Record<string, number[]>> = {};
    for (const view of ["elevation", "front", "plan"] as const) {
      const all = [Infinity, Infinity, -Infinity, -Infinity];
      for (const e of state.shapes[view]) {
        if (e.shape.role === "ground") continue;
        const q = ((per[e.shape.bone] ??= {})[view] ??= [Infinity, Infinity, -Infinity, -Infinity]);
        for (const ring of e.rings) for (const p of ring) for (const b of [all, q]) { b[0] = Math.min(b[0]!, p.x); b[1] = Math.min(b[1]!, p.y); b[2] = Math.max(b[2]!, p.x); b[3] = Math.max(b[3]!, p.y); }
      }
      line.push(`${view[0]} ${all.map(f).join(" ")}`);
    }
    console.log(`1:${scale} ${pose === "rest-inspect" ? "rest" : "pose"} root.y ${f(state.root.y)} | ${line.join(" | ")}`);
    if (pose === "rest-inspect" && scale === "50") {
      for (const [id, b] of Object.entries(state.bones) as [string, any][]) {
        if (!used.has(id) || small.test(id)) continue;
        console.log(`  ${id} o ${f(b.frame.o.x)} ${f(b.frame.o.y)} ${f(b.frame.o.z)} tip ${f(b.tip.x)} ${f(b.tip.y)} ${f(b.tip.z ?? 0)} | e ${(per[id]?.elevation ?? []).map(f).join(" ")} | f ${(per[id]?.front ?? []).map(f).join(" ")}`);
      }
    }
    if (pose === "rest-inspect") console.log(`  bones 1:${scale}: ${[...used].filter((id) => !small.test(id)).join(" ")}${[...used].some((id) => small.test(id)) ? " +fingers" : ""}`);
  }
}
