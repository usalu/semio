/** 🧮️ Measures the library silhouette guard for asset documents given as files, with the gates of `🧰️components-iou/measure.ts` (IoU, Hausdorff at most two features, bounding box within one feature) at every authored scale in the default pose.
 * Usage: `repo tools exec bun -- measure-asset-file.ts <asset json> ...`; exit code 1 when any view misses the gate. */
import { readFileSync } from "node:fs";
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

let failed = false;
for (const file of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset as Asset;
  const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
  const pose = asset.presentation.defaultPose;
  for (const scale of SCALE_DENOMINATORS) {
    if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored" || asset.representations[`${scale}`].status !== "authored") continue;
    const feature = featureOf(scale);
    const m = measureAsset(asset, scale, pose, undefined, feature);
    const bboxOk = m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
    const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
    const ok = bboxOk && rows.every((r) => r.ok);
    failed ||= !ok;
    console.log(`${asset.id} 1:${scale} ${pose} limit ${2 * feature} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
  }
}
process.exit(failed ? 1 : 0);
