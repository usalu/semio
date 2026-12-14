/** 🎯️ The share of its limit every distance check of the silhouette guard uses, unrounded: `bun exact.ts <id|file.json>…` prints per asset and authored scale the largest boundary distance of each view in millimetres to four decimals with its share of the limit (twice the smallest feature of the scale), the IoU, and a last line per asset with the largest share and `WITHIN` when no share exceeds 0.75 (a share of 0.75 exactly is within). Run it through `run.sh` of lane A.
 * @see ../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/measure.ts — the guard as the lanes print it */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

for (const arg of process.argv.slice(2)) {
  const asset = readDoc(arg).doc.asset;
  let worst = 0;
  for (const scale of [50, 100, 200, 500].filter((d) => asset.volumes?.[String(d)]?.status === "authored" && asset.representations[String(d)]?.status === "authored")) {
    const feature = featureOf(scale) as number;
    const m = measureAsset(asset, scale, undefined, undefined, feature) as any;
    const cells = VIEWPOINTS.map((v) => {
      const share = m.views[v].hausdorffM / (2 * feature);
      worst = Math.max(worst, share);
      return `${v} ${(m.views[v].hausdorffM * 1000).toFixed(4)} mm ${(share * 100).toFixed(2)}% IoU ${m.views[v].iou.toFixed(4)}`;
    });
    console.log(`${asset.id} 1:${scale} limit ${(2 * feature * 1000).toFixed(1)} mm: ${cells.join("; ")}`);
  }
  console.log(`${asset.id} largest share ${(worst * 100).toFixed(2)}% ${worst <= 0.75 + 1e-9 ? "WITHIN" : "ABOVE"}`);
}
