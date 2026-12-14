/** usage: bun time-sil.ts <step> <offset> : times measureAsset (subject) and sharpIou (oracle) of every <step>th asset */
import { SCALE_DENOMINATORS } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { featureOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { VIEWPOINTS, measureAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🌓️silhouette/🟦️.ts";
import { sharpIou } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️catalog-silhouette/🟦️.ts";
const [step, offset] = process.argv.slice(2).map(Number) as [number, number];
const entries = await assetPathsFromFiles();
console.log("assets", entries.length);
let a = 0, b = 0, n = 0;
for (let i = offset; i < entries.length; i += step) {
  const { asset } = (await readStreamedAsset(entries[i]!)) as { asset: any };
  const scales = SCALE_DENOMINATORS.filter((d) => asset.volumes[String(d)]?.status === "authored" && asset.representations[String(d)].status === "authored");
  const t0 = performance.now(); const ms: any[] = [];
  for (const s of scales) ms.push(measureAsset(asset, s, undefined, undefined, featureOf(s)));
  const t1 = performance.now();
  for (const m of ms) for (const v of VIEWPOINTS) await sharpIou(m.views[v]);
  const t2 = performance.now();
  a += t1 - t0; b += t2 - t1; n++;
  console.log(asset.id, scales.length, Math.round(t1 - t0), Math.round(t2 - t1));
}
console.log("assets", n, "measure s", Math.round(a / 1000), "sharp s", Math.round(b / 1000), "rss", Math.round(process.memoryUsage().rss / 1e6));
process.exit(0);
