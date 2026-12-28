/** 🔪️ Names the cut shapes of a drawing that lie outside the cut of the volume of its scale, with the farthest outline point of each (sampled every 50 mm) in view metres: `bun cut-probe.ts <scale> <drawing>`.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { planOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts";
import { distanceToRegion, measureCutAgreement, volumeCut } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts";
import { evaluateDrawing } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

type P = { readonly x: number; readonly y: number };
const [scale, drawingId] = [Number(process.argv[2]), process.argv[3]!];
const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
const plan = planOf(asset, scale, drawingId);
const state = evaluateDrawing(plan.asset, { kind: "pose", pose: plan.asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: scale } });
const groups = volumeCut(asset, scale, drawingId);
const round = (v: number): number => Number(v.toFixed(3));
for (const cut of (state.shapes as any)[plan.viewpoint].filter((s: any) => s.shape.cut === true)) {
  const points = (cut.rings as P[][]).flatMap((ring) => ring.flatMap((a, i) => { const b = ring[(i + 1) % ring.length]!; const n = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / 0.05)); return Array.from({ length: n }, (_, k) => ({ x: a.x + ((b.x - a.x) * k) / n, y: a.y + ((b.y - a.y) * k) / n })); }));
  const worst = points.map((p) => [distanceToRegion(p, groups as never), p] as const).sort((a, b) => b[0] - a[0])[0];
  if (worst !== undefined && worst[0] > 0.05) console.log(cut.shape.id, cut.shape.material, round(worst[0]), round(worst[1].x), round(worst[1].y), JSON.stringify((cut.rings as P[][]).map((r) => [Math.min(...r.map((p) => p.x)), Math.min(...r.map((p) => p.y)), Math.max(...r.map((p) => p.x)), Math.max(...r.map((p) => p.y))].map(round))).slice(0, 240));
}
const measured = measureCutAgreement(asset, scale, drawingId);
console.log("solids cut", groups.length, "drawn cuts", measured.drawnCuts, "outside mm", measured.outsideMm.toFixed(3), "uncovered mm", measured.uncoveredMm.toFixed(3));
