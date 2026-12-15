/** 🌓️ The silhouette guard `measure.ts --poses` on an asset file that is not the catalog file (the file as it was before a change): `bun silhouette-file.ts <asset json>` prints the same rows.
 * @see ../../../../🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts — the guard this repeats */
import { readFileSync } from "node:fs";
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const { asset } = JSON.parse(readFileSync(process.argv[2]!, "utf8")) as { asset: Asset };
const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
for (const scale of SCALE_DENOMINATORS) {
  if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored" || asset.representations[`${scale}`].status !== "authored") continue;
  const feature = featureOf(scale);
  for (const pose of asset.poses.filter((candidate) => candidate.key !== true).map((candidate) => candidate.id)) {
    const m = measureAsset(asset, scale, pose, undefined, feature);
    const bboxOk = pose !== asset.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
    const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, r: m.views[v].recall, p: m.views[v].precision, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
    console.log(`${asset.id} 1:${scale} ${pose} feature ${feature} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} r ${r.r.toFixed(3)} p ${r.p.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${bboxOk && rows.every((r) => r.ok) ? "PASS" : "FAIL"}`);
  }
}
