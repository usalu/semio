/** 🤸️ The silhouette guard of an asset in EVERY pose that is not a key pose, not only in the default one: poses.ts <id | file.json> [--scales 50,100] [--poses a,b] prints per scale and pose the bounding box and, per view, IoU and largest boundary distance of the drawing against the body (limits of `🧊️catalog-silhouette`: IoU 0.92, twice the smallest feature), and one `POSES` line with the worst of each.
 * @see ../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/measure.ts — the default-pose measure */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { scales: { type: "string" }, poses: { type: "string" } } });
for (const target of positionals) {
  const asset = target.endsWith(".json") ? JSON.parse(readFileSync(target, "utf8")).asset : (await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === target)!)).asset;
  const scales = (values.scales ?? "50,100,200,500").split(",").map(Number).filter((d) => asset.volumes?.[String(d)]?.status === "authored" && asset.representations[String(d)]?.status === "authored");
  const poses: string[] = values.poses?.split(",") ?? asset.poses.filter((p: { key?: boolean }) => p.key !== true).map((p: { id: string }) => p.id);
  let bad = 0, worstIou = 1, worstShare = 0, where = "";
  for (const scale of scales) {
    const feature = featureOf(scale);
    for (const pose of poses) {
      const m = measureAsset(asset, scale, pose, undefined, feature);
      const vs = VIEWPOINTS.map((v: string) => {
        const { iou, hausdorffM } = m.views[v as never] as { iou: number; hausdorffM: number };
        const share = hausdorffM / (2 * feature);
        if (iou < worstIou) worstIou = iou;
        if (share > worstShare) { worstShare = share; where = `1:${scale} ${pose} ${v}`; }
        return `${v} ${iou.toFixed(4)}${iou < 0.92 ? (bad++, "!") : ""}/${(hausdorffM * 1000).toFixed(1)}mm${share > 1 ? (bad++, "!") : ""}`;
      }).join("  ");
      console.log(`${asset.id} 1:${scale} ${pose}${pose === asset.presentation.defaultPose ? "*" : ""} limit ${(2000 * feature).toFixed(0)}mm  ${vs}`);
    }
  }
  console.log(`POSES ${asset.id} scales ${scales.join(",")}: ${bad} failing checks over ${poses.length} poses; worst IoU ${worstIou.toFixed(4)}, worst distance ${(100 * worstShare).toFixed(0)} % of its limit at ${where}`);
}
