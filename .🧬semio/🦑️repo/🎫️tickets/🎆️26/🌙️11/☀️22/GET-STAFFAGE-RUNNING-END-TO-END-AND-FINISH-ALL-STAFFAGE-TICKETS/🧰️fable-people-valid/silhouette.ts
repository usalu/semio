/** 📐️ The default-pose rows of the library silhouette guard before and after a hand edit: `bun silhouette.ts <catalog json> <candidate json>` measures both files at every authored scale in the default pose with the measurement and gate of `measure.ts` of the components lane and prints one `BEFORE` and one `AFTER` row per scale, then `SAME`, `BETTER` or `WORSE` per scale (worse: a row that passed fails, or a view lost more than 0.002 IoU or gained more than a tenth of a feature in Hausdorff distance); exit code 1 when a scale is worse.
 * @see ../../../☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts */
import { readFileSync } from "node:fs";
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

type Row = { ok: boolean; views: { v: string; iou: number; h: number }[]; line: string };
function rows(file: string): Map<number, Row> {
  const { asset } = JSON.parse(readFileSync(file, "utf8")) as { asset: Asset };
  const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
  const out = new Map<number, Row>();
  for (const scale of SCALE_DENOMINATORS) {
    if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored" || asset.representations[`${scale}`].status !== "authored") continue;
    const feature = featureOf(scale);
    const m = measureAsset(asset, scale, asset.presentation.defaultPose, undefined, feature);
    const bboxOk = m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
    const views = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
    const ok = bboxOk && views.every((r) => r.ok);
    out.set(scale, { ok, views, line: `1:${scale} ${asset.presentation.defaultPose} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${views.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}` });
  }
  return out;
}
const [before, after] = [rows(process.argv[2]!), rows(process.argv[3]!)];
let worse = false;
for (const [scale, b] of before) {
  const a = after.get(scale)!;
  console.log(`BEFORE ${b.line}\nAFTER  ${a.line}`);
  const feature = featureOf(scale);
  const lost = (b.ok && !a.ok) || a.views.some((r, i) => r.iou < b.views[i]!.iou - 0.002 || r.h > b.views[i]!.h + 0.1 * feature);
  const same = a.line === b.line;
  worse ||= lost;
  console.log(`${lost ? "WORSE" : same ? "SAME" : "BETTER"} 1:${scale}${same || lost ? "" : " (within 0.002 IoU and a tenth of a feature, or better)"}`);
}
process.exit(worse ? 1 : 0);
