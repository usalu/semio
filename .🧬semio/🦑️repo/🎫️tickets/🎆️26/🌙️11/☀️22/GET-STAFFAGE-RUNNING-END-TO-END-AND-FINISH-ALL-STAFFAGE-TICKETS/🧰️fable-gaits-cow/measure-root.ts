/** 📐️ The silhouette guard of `🧰️components-iou/measure.ts` for assets of any catalog root (a staged copy): `repo tools exec bun -- measure-root.ts <catalog root> [--poses] <slug>…` prints per authored scale and pose (the default pose, or every non-key pose with `--poses`) the body box, and per view IoU, recall, precision and Hausdorff distance against the gate (IoU, at most two features, box within one feature in the default pose); exit code 1 when a row misses.
 * @see ../../../../🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts — the same loop on the live catalog */
import { SCALE_DENOMINATORS, type Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";

const [root, ...args] = process.argv.slice(2) as [string, ...string[]];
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
      const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
      const ok = bboxOk && rows.every((r) => r.ok);
      failed ||= !ok;
      console.log(`${slug} 1:${scale} ${pose} feature ${feature} bbox ${m.bbox.map((b) => b.toFixed(4)).join("/")} ${bboxOk ? "ok" : "BBOX"} | ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
    }
  }
}
process.exit(failed ? 1 : 0);
