/** 📍️ The drawn shapes and the body solids of one view of the default pose whose box holds a point: at.ts <id|file.json> <scale> <view> <x> <y> [margin m] prints id, bone, kind, solid hint and box of each. */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { project, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [name, scaleArg, view, xs, ys, ms] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const [x, y, m] = [Number(xs), Number(ys), Number(ms ?? 0)];
const state: any = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scaleArg) } } as never);
const f = (n: number): string => n.toFixed(4);
for (const s of state.shapes[view!]) {
  const points = (s.rings as { x: number; y: number }[][]).flat();
  const [x0, x1, y0, y1] = [Math.min(...points.map((p) => p.x)), Math.max(...points.map((p) => p.x)), Math.min(...points.map((p) => p.y)), Math.max(...points.map((p) => p.y))];
  if (x < x0 - m || x > x1 + m || y < y0 - m || y > y1 + m) continue;
  console.log(`shape ${s.shape.id}@${s.shape.bone} ${s.shape.kind} ${s.shape.role} filled ${s.shape.filled} z ${s.shape.z} solid ${JSON.stringify(s.shape.solid ?? null)} box x ${f(x0)}..${f(x1)} y ${f(y0)}..${f(y1)}`);
}
for (const w of worldSolids(asset, state.bones as never, Number(scaleArg)) as any[]) {
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (let i = 0; i < w.positions.length; i += 3) { const p = project(view as never, w.positions[i], w.positions[i + 1], w.positions[i + 2]); x0 = Math.min(x0, p.x); x1 = Math.max(x1, p.x); y0 = Math.min(y0, p.y); y1 = Math.max(y1, p.y); }
  if (x < x0 - m || x > x1 + m || y < y0 - m || y > y1 + m) continue;
  console.log(`solid ${w.id}@${w.bone} box x ${f(x0)}..${f(x1)} y ${f(y0)}..${f(y1)}`);
}
