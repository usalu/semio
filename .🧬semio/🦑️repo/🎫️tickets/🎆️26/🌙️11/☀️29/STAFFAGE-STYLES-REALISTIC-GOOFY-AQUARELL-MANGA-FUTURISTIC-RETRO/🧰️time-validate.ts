import { streamAssetsFromFiles } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateAsset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
let n = 0; const t0 = performance.now();
for await (const loaded of streamAssetsFromFiles()) {
  const t = performance.now();
  const issues = validateAsset(loaded.asset);
  n++;
  if (n <= 15 || n % 50 === 0) console.log(n, loaded.asset.id, issues.length, Math.round(performance.now() - t), "ms");
  if (n >= 60) break;
}
console.log("total", n, Math.round(performance.now() - t0), "ms");
