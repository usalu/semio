/** 🧘️ Holds one asset to the check an `everyPose` listing puts it under, with its numbers: `$BUN prove-every-pose.ts <slug>` measures every pose that is neither a key pose nor the default pose at every authored scale (IoU at least `gate.iou` of the fixture per view, largest boundary distance at most two smallest features) and lists every miss. Exit 1 on a miss.
 *
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️catalog-silhouette/🟦️.ts — `everyPose`, the check this repeats without stopping at the first miss
 */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const STAFFAGE = resolve(import.meta.dir, "../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string) => import(join(STAFFAGE, path));
const { assetPathsFromFiles, readStreamedAsset } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { featureOf } = await load("🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts");
const { VIEWPOINTS, measureAsset } = await load("🧪️tests/🧰️support/🌓️silhouette/🟦️.ts");
const { gate } = JSON.parse(readFileSync(join(STAFFAGE, "🧫️fixtures/🧊️catalog-silhouette/🔣️.json"), "utf8"));

const slug = process.argv[2]!;
const entry = (await assetPathsFromFiles()).find((e: { folder: string }) => e.folder === slug);
const { asset } = await readStreamedAsset(entry);
const poses = asset.poses.filter((pose: { key?: boolean; id: string }) => pose.key !== true && pose.id !== asset.presentation.defaultPose);
const misses: string[] = [];
let measured = 0;
let worst = 1;
for (const scale of [50, 100, 200, 500]) {
  if (asset.volumes[scale]?.status !== "authored" || asset.representations[scale].status !== "authored") continue;
  const feature = featureOf(scale);
  for (const pose of poses) {
    const found = measureAsset(asset, scale, pose.id, undefined, feature);
    for (const view of VIEWPOINTS) {
      const { iou, hausdorffM } = found.views[view];
      measured++;
      worst = Math.min(worst, iou);
      if (iou < gate.iou) misses.push(`${slug} 1:${scale} ${pose.id} ${view}: IoU ${iou.toFixed(4)} against at least ${gate.iou}`);
      if (hausdorffM > 2 * feature) misses.push(`${slug} 1:${scale} ${pose.id} ${view}: Hausdorff ${hausdorffM.toFixed(4)} m against at most ${2 * feature} m`);
    }
  }
}
console.log(`${slug}: ${poses.length} poses, ${measured} views, worst IoU ${worst.toFixed(4)}, ${misses.length} misses`);
if (misses.length > 0) console.log(misses.join("\n"));
process.exit(misses.length > 0 || poses.length === 0 ? 1 : 0);
