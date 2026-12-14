/** 🛡️ The two catalog guards for one asset file, measured exactly as their suites measure them: the silhouette guard (bounding box within one smallest feature of `dimensions`, IoU at least the gate of the fixture and Hausdorff distance at most two features per view and authored scale, in the default pose and, when the asset draws a `body` shape, in every pose that is no key pose) and the three-views guard (every authored scale draws the three views, every pose and clip instant evaluates to finite geometry, the default pose is one object that matches the dimensions). Usage: bun guard.ts <asset document json> [--every-pose: measure the other poses also when no `body` shape is drawn]
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️catalog-silhouette/🟦️.ts
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts */
import { readFileSync } from "node:fs";
import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { VIEWPOINTS, measureAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { authoredScales, consistency, sweep } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";
import type { Json } from "./lib.ts";

const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset as Json;
const gate = JSON.parse(readFileSync(`${import.meta.dir}/../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️catalog-silhouette/🔣️.json`, "utf8")).gate as { iou: number };
const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM] as number[];
const scales = ([50, 100, 200, 500] as const).filter((d) => asset.volumes?.[String(d)]?.status === "authored" && asset.representations[String(d)].status === "authored");
const drawsBody = scales.some((d) => VIEWPOINTS.some((view) => (asset.representations[String(d)].geometry[view] as Json[]).some((shape) => shape.kind === "body")));
const others = (asset.poses as Json[]).filter((pose) => pose.key !== true && pose.id !== asset.presentation.defaultPose).map((pose) => pose.id as string);
let bad = 0;
for (const d of scales) {
  const feature = featureOf(d);
  for (const pose of [undefined, ...(drawsBody || process.argv.includes("--every-pose") ? others : [])]) {
    const m = measureAsset(asset as never, d, pose, undefined, feature);
    const box = pose === undefined ? m.bbox.map((b: number, k: number) => `${b.toFixed(3)}/${dims[k]}${Math.abs(b - dims[k]!) > feature ? "✗" : ""}`).join(" ") : "-";
    const views = VIEWPOINTS.map((v) => `${v} iou ${m.views[v].iou.toFixed(3)}${m.views[v].iou < gate.iou ? "✗" : ""} h ${(m.views[v].hausdorffM * 1000).toFixed(0)}mm${m.views[v].hausdorffM > 2 * feature ? "✗" : ""}`).join(" | ");
    const line = `GATE 1:${d} ${pose ?? "default"} bbox ${box} | ${views}`;
    if (line.includes("✗")) bad++;
    console.log(line);
  }
}
console.log(`SILHOUETTE ${asset.id}: ${bad} failing row(s) at IoU ${gate.iou}, body shapes ${drawsBody ? `drawn, ${others.length} other pose(s) measured` : "not drawn"}`);
const findings = authoredScales(asset as never).flatMap((d) => [...sweep(asset as never, d), ...consistency(asset as never, d)]);
for (const f of findings) console.log(`THREE-VIEWS ${f.check}: ${f.message}`);
console.log(`THREE-VIEWS ${asset.id}: ${findings.length} finding(s) over 1:${authoredScales(asset as never).join(", 1:")}`);
console.log(`GUARD ${asset.id}: ${bad + findings.length === 0 ? "✓" : "✗"}`);
process.exitCode = bad + findings.length === 0 ? 0 : 1;
