/** 🏭️ The files of the shard case folders, one definition for all of them: a folder differs from the next in its number only. `bun 🟦️.ts` writes the folders of the derived shard count and removes the folders beyond it.
 *
 * @see ../🟦️.ts — the case; its quick scenario proves that the folders are exactly these files
 */
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** 📄️ The two files of shard `n` (from 1). */
export const shardFiles = (n: number): Record<string, string> => ({
  "🟦️.ts": `/** 🧩️ Shard ${n} of the catalog silhouette sweep.
 *
 * @see ../🧊️catalog-silhouette/🟦️.ts — the sweep, the findings and the dealing of the assets into shards
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { shardScenarios } from "../🧊️catalog-silhouette/🟦️.ts";

export default defineTestAdapter({ implementation: "typescript", scenarios: shardScenarios(${n - 1}) });
`,
  "🥒️.feature": `@capability-staffage-catalog-silhouette
@oracle-sharp-polygon-clipping-staffage-catalog-silhouette
@comparison-staffage-geometry-mm-v1
Feature: Shard ${n} of the catalog silhouette sweep agrees in every view
  The assets of shard ${n} (dealt round-robin from the catalog, so the shards together sweep every asset once) are measured exactly as in \`catalog-silhouette\`: the bounding box of the volume within 8 % of \`dimensions\`, the IoU of each view at least 0.80 and the largest boundary distance at most two smallest features, at every authored scale.
  The sweep never stops at the first faulty asset: it collects every finding (asset, scale, view, measured and declared) and fails once at the end with the whole list.

  THE REFERENCES are sharp (librsvg rasterises the same polygons, within 0.06 of the owned raster) and polygon-clipping (exact areas for the assets of the fixture).

  @id-asset-agreement
  @level-long
  @mode-differential
  Scenario: Each asset of the shard agrees in each view
    Given an asset in its presentation pose
    When its volume is tessellated, carried by the bone frames and projected into the three views
    Then the bounding box is within 8 % of the dimensions, the IoU of each view is at least 0.80 and the sharp rasterisation agrees within 0.06

  @id-every-pose
  @level-long
  @mode-differential
  Scenario: An asset of the shard drawn from its body agrees in every pose
    Given an asset whose drawing holds a \`body\` shape, a part drawn from its body solids, as the fixture lists it under \`everyPose\`
    When it is measured in every pose that is no key pose at every authored scale
    Then the IoU of each view is at least the gate and the largest boundary distance at most two smallest features, as in its presentation pose
`,
});

if (import.meta.main) {
  const budget = (await import("../../../🧫️fixtures/🧊️catalog-silhouette-budget/🔣️.json", { with: { type: "json" } })).default;
  const { assetPathsFromFiles } = await import("../../../🔨️modules/🗂️catalog/📥️files/🟦️.ts");
  const { shardCountOf } = await import("../../🧰️support/🧩️shards/🟦️.ts");
  const count = shardCountOf(budget, (await assetPathsFromFiles()).length);
  const tests = fileURLToPath(new URL("../..", import.meta.url));
  for (const name of readdirSync(tests)) {
    const number = /^🧊️catalog-silhouette-shard-(\d+)$/u.exec(name);
    if (number !== null && Number(number[1]) > count) rmSync(join(tests, name), { recursive: true, force: true });
  }
  for (let n = 1; n <= count; n++) {
    const folder = join(tests, `🧊️catalog-silhouette-shard-${n}`);
    if (!existsSync(folder)) mkdirSync(folder);
    for (const [file, text] of Object.entries(shardFiles(n))) writeFileSync(join(folder, file), text);
  }
  console.log(`${count} shard folders`);
}
