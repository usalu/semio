/** 📏 Which shapes give a view its extent: `bun extents.ts <asset document json> <scale> <x|y|z>` evaluates the drawing of the scale in the default pose as `volumes-views-disagree` does and prints, for each of the two views that show the axis, the extent and the five shapes that reach furthest at either end (millimetres, stroke pens included).
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts — `viewsDisagreeRule` */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, scale, axis] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const d = Number(scale);
const state = evaluate(asset, { kind: "pose", pose: process.env.POSE ?? asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } }) as any;
const axes: Record<string, readonly [string, string]> = { elevation: ["x", "y"], front: ["z", "y"], plan: ["x", "z"] };
for (const view of ["elevation", "front", "plan"]) {
  const index = axes[view]!.indexOf(axis!);
  if (index < 0) continue;
  const rows: { id: string; bone: string; lo: number; hi: number }[] = [];
  for (const item of state.shapes[view]) {
    if (!["body", "detail", "glazing"].includes(item.shape.role)) continue;
    const points = item.rings.flat();
    if (points.length === 0) continue;
    const stroke = !item.closed || item.shape.filled === false;
    const pen = stroke ? ((item.shape.penMm ?? asset.representations[scale!].pens?.[item.shape.role] ?? 0) * d) / 2000 : 0;
    const values = points.map((q: { x: number; y: number }) => (index === 0 ? q.x : q.y));
    rows.push({ id: item.shape.id, bone: item.shape.bone, lo: (Math.min(...values) - pen) * 1000, hi: (Math.max(...values) + pen) * 1000 });
  }
  const lo = Math.min(...rows.map((r) => r.lo));
  const hi = Math.max(...rows.map((r) => r.hi));
  console.log(`${view} ${axis}: ${lo.toFixed(1)} … ${hi.toFixed(1)} = ${(hi - lo).toFixed(1)} mm`);
  console.log(`  low:  ${[...rows].sort((a, b) => a.lo - b.lo).slice(0, 5).map((r) => `${r.id} (${r.bone}) ${r.lo.toFixed(1)}`).join(", ")}`);
  console.log(`  high: ${[...rows].sort((a, b) => b.hi - a.hi).slice(0, 5).map((r) => `${r.id} (${r.bone}) ${r.hi.toFixed(1)}`).join(", ")}`);
}
