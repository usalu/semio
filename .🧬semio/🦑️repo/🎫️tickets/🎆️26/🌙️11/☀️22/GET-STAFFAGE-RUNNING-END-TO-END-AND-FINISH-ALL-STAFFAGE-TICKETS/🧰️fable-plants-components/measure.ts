/** 📏 The silhouette guard measure of asset document files (candidates that are not in the catalog yet) at every authored scale in every pose that is no key pose (with `--default-pose` in `presentation.defaultPose` only, the gate of the catalog-wide `catalog-silhouette` guard): the same `measureAsset`, gate and line format as the measure of the ENGINE-NEUTRAL ticket, which reads catalog assets only.
 * Usage: `bun measure.ts [--default-pose] <asset document json>...`; exit code 1 when any view misses the gate (IoU, Hausdorff at most two features, bounding box of the default pose within one feature).
 * @see ../../../☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts */
import { readFileSync } from "node:fs";
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

let failed = false;
const defaultPose = process.argv.includes("--default-pose");
for (const file of process.argv.slice(2).filter((a) => !a.startsWith("--"))) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset as Asset;
  const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
  for (const scale of SCALE_DENOMINATORS) {
    if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored" || asset.representations[`${scale}`].status !== "authored") continue;
    const feature = featureOf(scale);
    for (const pose of defaultPose ? [asset.presentation.defaultPose] : asset.poses.filter((p) => p.key !== true).map((p) => p.id)) {
      const m = measureAsset(asset, scale, pose, undefined, feature);
      const bboxOk = pose !== asset.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
      const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
      const ok = bboxOk && rows.every((r) => r.ok);
      failed ||= !ok;
      console.log(`${asset.id} 1:${scale} ${pose} feature ${feature} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
    }
  }
}
process.exit(failed ? 1 : 0);
