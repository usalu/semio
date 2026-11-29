/** [DEBUG] Times validateAsset on a few assets. Usage: bun profile-check.ts <asset.json>... */
import { readFileSync } from "node:fs";
import { validateAsset } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
for (const file of process.argv.slice(2)) {
  const asset = (JSON.parse(readFileSync(file, "utf8")) as { asset: never }).asset;
  const t = performance.now();
  const issues = validateAsset(asset, {});
  console.log(`[DEBUG] ${((performance.now() - t) / 1000).toFixed(2)} s ${issues.length} issues ${file.split("/").slice(-2).join("/")}`);
}
