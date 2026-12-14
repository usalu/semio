/** 📏️ The measure of `ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts` (same box test and row gates) with the catalog root to read given by `--catalog <root>`: the library silhouette guard for staffage assets at every authored scale (default pose, or every non-key pose with `--poses`).
 * Usage: `repo tools exec bun -- measure.ts [--poses] <slug> ...`; exit code 1 when any view misses the gate (IoU, Hausdorff at most two features, bounding box within one feature). */
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const argv = process.argv.slice(2);
const at = argv.indexOf("--catalog");
const root = at < 0 ? undefined : argv[at + 1];
const args = at < 0 ? argv : [...argv.slice(0, at), ...argv.slice(at + 2)];
const everyPose = args.includes("--poses");
const entries = await assetPathsFromFiles(root);
let failed = false;
for (const slug of args.filter((a) => !a.startsWith("--"))) {
  const { asset } = (await readStreamedAsset(entries.find((e) => e.folder === slug)!)) as { asset: Asset };
  const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
  const poses = everyPose ? asset.poses.filter((p) => p.key !== true).map((p) => p.id) : [asset.presentation.defaultPose];
  for (const scale of SCALE_DENOMINATORS) {
    if ((asset.volumes as Record<string, { status: string }>)[String(scale)]?.status !== "authored" || asset.representations[`${scale}`].status !== "authored") continue;
    const feature = featureOf(scale);
    for (const pose of poses) {
      const m = measureAsset(asset, scale, pose, undefined, feature);
      const bboxOk = pose !== asset.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
      const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, r: m.views[v].recall, p: m.views[v].precision, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
      const ok = bboxOk && rows.every((r) => r.ok);
      failed ||= !ok;
      console.log(`${slug} 1:${scale} ${pose} feature ${feature} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} r ${r.r.toFixed(3)} p ${r.p.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
    }
  }
}
process.exit(failed ? 1 : 0);
