/** 🪞 The body of one scale against its own drawing exactly as `volumes-silhouette` measures it (`measureBodyView`: filled shapes, unfilled outlines and open strokes widened by their pen, hard and soft boundary distances), unlike `sil.ts`, which compares the filled shapes only. With `--without <regex>` the drawing shapes whose id matches are left out first, to see which shapes carry a finding. Usage: bun view.ts <slug>|--file <json> <scale> [--without <regex>]
 * @see ./sil.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { VOLUME_LIMITS, featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { VIEWPOINTS, measureBodyView, worldSolids, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { catalogFile, softIdsOf, type Json } from "./lib.ts";

const args = process.argv.slice(2);
const file = args[0] === "--file" ? (args.shift(), args.shift()!) : catalogFile(args.shift()!);
const d = Number(args[0]);
const without = args.includes("--without") ? new RegExp(args[args.indexOf("--without") + 1]!) : undefined;
const asset = JSON.parse(readFileSync(file, "utf8")).asset as Json;
if (without !== undefined) for (const [view, shapes] of Object.entries(asset.representations[String(d)].geometry as Record<string, Json[]>)) asset.representations[String(d)].geometry[view] = shapes.filter((s) => !without.test(s.id));
const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
const body = worldSolids(asset as never, state.bones as never, d, "body") as readonly World[];
const feature = featureOf(d as never, VOLUME_LIMITS.minFeatureMm);
const mm = (x: number): string => (x * 1000).toFixed(1);
for (const view of VIEWPOINTS) {
  const v = measureBodyView(asset as never, state as never, body, view, d, feature, softIdsOf(asset, d));
  const hard = (view === "elevation" ? VOLUME_LIMITS.silhouetteP95FeaturesElevation : VOLUME_LIMITS.silhouetteP95FeaturesOther) * feature;
  console.log(`${asset.id} 1:${d} ${view}${without === undefined ? "" : ` without ${without.source}`}: iou ${v.iou.toFixed(3)}, p95 ${mm(v.p95M)} mm (at most ${mm(hard)}), soft p95 ${mm(v.p95SoftM)} mm (at most ${mm(Math.max(hard, VOLUME_LIMITS.softMassExtentFraction * v.softExtentM))}), largest ${mm(v.hausdorffM)} mm`);
}
