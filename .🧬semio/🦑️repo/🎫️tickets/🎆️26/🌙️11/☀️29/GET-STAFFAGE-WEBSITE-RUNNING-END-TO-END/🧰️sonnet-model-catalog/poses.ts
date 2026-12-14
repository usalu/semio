/** Heap and rss after each pose GLB of one asset (scale 100): bun poses.ts <asset> */
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { writeGlbDetailed } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🧊️glb/🟦️.ts";
const mb = (n: number): number => Math.round(n / 1e6);
const { asset } = await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === process.argv[2])!);
for (const pose of asset.poses) {
  const started = performance.now();
  const r = await writeGlbDetailed(asset, { style: "realistic", scale: 100, pose: pose.id } as never);
  const peak = process.memoryUsage().rss;
  Bun.gc(true);
  console.log(`[pose] ${pose.id} ${Math.round(performance.now() - started)} ms bytes ${r.bytes.length} peak rss ${mb(peak)} after gc rss ${mb(process.memoryUsage().rss)} heap ${mb(process.memoryUsage().heapUsed)}`);
}
process.exit(0);
