#!/usr/bin/env repo
/** 🔎️ Lists every asset row of the catalog-silhouette gate that fails (IoU below the gate or Hausdorff above two features), instead of stopping at the first; `repo ./silhouette-scan.ts [asset-folder ...]`. */
import { SCALE_DENOMINATORS, type Asset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { VIEWPOINTS, measureAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🌓️silhouette/🟦️.ts";
import { fixture } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧰️.ts";

const gate = fixture<{ gate: { iou: number } }>("🧊️catalog-silhouette").gate.iou;
const args = process.argv.slice(2);
const mode = args.find((a) => a === "--first" || a === "--last");
const only = args.filter((a) => !a.startsWith("--"));
const inFlux = (category: string): boolean => /houses|humans|vegetation/u.test(category);
const entries = (await assetPathsFromFiles()).filter((entry) => (only.length === 0 || only.includes(entry.folder)) && (mode === undefined || (mode === "--last") === inFlux(entry.categoryFolder)));
let bad = 0;
for (const entry of entries) {
  const { asset } = (await readStreamedAsset(entry)) as { asset: Asset };
  const scales = SCALE_DENOMINATORS.filter((d) => (asset.volumes as Record<string, { status: string }>)[String(d)]?.status === "authored");
  const started = performance.now();
  for (const scale of scales) {
    if (asset.representations[String(scale) as keyof typeof asset.representations].status !== "authored") continue;
    const feature = featureOf(scale);
    const m = measureAsset(asset, scale, undefined, undefined, feature);
    for (const view of VIEWPOINTS) {
      const row = m.views[view];
      if (row.iou < gate || row.hausdorffM > 2 * feature) {
        bad++;
        console.log(JSON.stringify({ asset: asset.id, folder: entry.folder, category: entry.categoryFolder, scale, view, pose: asset.presentation.defaultPose, distanceM: row.hausdorffM, limitM: 2 * feature, iou: row.iou, iouGate: gate }));
      }
    }
  }
  console.error(entry.folder, Math.round(performance.now() - started), "ms");
}
console.log(JSON.stringify({ done: true, assets: entries.length, failingRows: bad }));
