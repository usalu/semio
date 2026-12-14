/** 📐️ The library silhouette guard of one asset file (a trial copy that is not in the catalog yet) at the given scales over every non-key pose: the same measurement and gate as `measure.ts --poses` of the components lane.
 * Usage: `measure-file.ts <asset json> <scales, e.g. 200,500>`; exit code 1 when any view misses the gate.
 * @see ../../../☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts — the catalog version */
import { readFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [file, scales] = process.argv.slice(2);
const { asset } = JSON.parse(readFileSync(file!, "utf8")) as { asset: Asset };
const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
let failed = false;
for (const scale of scales!.split(",").map(Number) as (50 | 100 | 200 | 500)[]) {
  const feature = featureOf(scale);
  for (const pose of asset.poses.filter((p) => p.key !== true).map((p) => p.id)) {
    const m = measureAsset(asset, scale, pose, undefined, feature);
    const bboxOk = pose !== asset.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
    const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
    const ok = bboxOk && rows.every((r) => r.ok);
    failed ||= !ok;
    console.log(`${asset.id} 1:${scale} ${pose} feature ${feature} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
  }
}
process.exit(failed ? 1 : 0);
