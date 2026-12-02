/** 🛰️ Which shape makes each edge of the styled box, against the realistic box, in one pose: `sh ./🧰️run.sh ./🛰️edges-a.ts <category/slug> <scale> [pose]`. */
import fs from "node:fs";
import path from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const CATALOG = path.resolve(import.meta.dirname, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const [folder, scale, poseId] = process.argv.slice(2);
const asset = JSON.parse(fs.readFileSync(path.join(CATALOG, folder!, "🔣️.json"), "utf8")).asset;
const rendition = JSON.parse(fs.readFileSync(path.join(CATALOG, folder!, "🎭️styles", "futuristic", "🔣️.json"), "utf8")).rendition;
const pose = poseId ?? asset.presentation.defaultPose;
const styled = { ...asset, representations: { ...asset.representations, [scale!]: { ...asset.representations[scale!], geometry: rendition.representations[scale!].geometry } } };
for (const [label, a] of [["real", asset], ["styled", styled]] as const) {
  const state = evaluate(a, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(scale) } } as never);
  for (const view of ["elevation", "front", "plan"] as const) {
    const edge = [[Infinity, ""], [Infinity, ""], [-Infinity, ""], [-Infinity, ""]] as [number, string][];
    for (const e of state.shapes[view]) {
      if (e.shape.role === "ground") continue;
      for (const ring of e.rings) for (const p of ring) {
        if (p.x < edge[0]![0]) edge[0] = [p.x, e.shape.id];
        if (p.y < edge[1]![0]) edge[1] = [p.y, e.shape.id];
        if (p.x > edge[2]![0]) edge[2] = [p.x, e.shape.id];
        if (p.y > edge[3]![0]) edge[3] = [p.y, e.shape.id];
      }
    }
    console.log(label, view, edge.map(([n, id]) => `${n.toFixed(3)} ${id}`).join(" | "));
  }
}
