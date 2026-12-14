/** Heap and rss after each stage of the rest unit of one asset: bun stages.ts <asset> */
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { exportIssues, volumeIssues } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volume/🟦️.ts";
import { auditGeometry } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts";
const mb = (n: number): number => Math.round(n / 1e6);
const show = (label: string): void => { Bun.gc(true); const m = process.memoryUsage(); console.log(`[stage] ${label} rss ${mb(m.rss)} heap ${mb(m.heapUsed)}`); };
const { asset } = await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === process.argv[2])!);
show("read");
volumeIssues(asset); show("volumeIssues");
exportIssues(asset); show("exportIssues");
await auditGeometry(asset); show("auditGeometry");
process.exit(0);
