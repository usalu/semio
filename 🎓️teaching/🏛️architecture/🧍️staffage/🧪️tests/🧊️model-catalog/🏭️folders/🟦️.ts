/** 🏭️ The files of the shard case folders, one definition for all of them: a folder differs from the next in its number only. `bun 🟦️.ts` writes the folders of the packing and removes the folders beyond it.
 *
 * @see ../🟦️.ts — the case; its quick scenario proves that the folders are exactly these files
 */
import { existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** 📄️ The two files of shard `n` (from 1). */
export const shardFiles = (n: number): Record<string, string> => ({
  "🟦️.ts": `/** 🧩️ Shard ${n} of the asset sweep of the model catalog.
 *
 * @see ../🧊️model-catalog/🟦️.ts — the audit, the units of work and their packing into shards
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { shardScenarios } from "../🧊️model-catalog/🟦️.ts";

export default defineTestAdapter({ implementation: "typescript", scenarios: shardScenarios(${n - 1}) });
`,
  "🥒️.feature": `@capability-staffage-model-catalog
@oracle-khronos-gltf-validator-staffage-models
@comparison-ordered-json-v1
Feature: Every asset of shard ${n} of the catalog has a valid 3D model set
  The units of shard ${n}, packed by estimated work from the plan of the catalog (assets, or groups of clips and poses of an asset too large for one shard), are audited exactly as in \`model-catalog\`; the shards together audit every asset, clip and pose once.

  THE REFERENCES are the Khronos gltf-validator, three's GLTFLoader and FBXLoader, assimp (assimpjs), Ajv with the semio.model/v1 schema, fflate, an independent weld-and-count of edges
  for watertightness and the physical dimensions of the asset.

  @id-asset-model-sets
  @level-long
  @mode-differential
  Scenario: Each asset offers and validates its models
    Given a unit of an asset and its batch export
    When the volume, the exports, the geometry, every pose GLB with seven variants, every clip FBX loaded by three and assimp, the model JSON with Ajv, the ZIP and the extent against \`dimensions\` (without contact surfaces of role \`ground\`) are audited
    Then no check reports a finding that is not a stated limitation
`,
});

if (import.meta.main) {
  const budget = (await import("../../../🧫️fixtures/🧊️model-catalog-budget/🔣️.json", { with: { type: "json" } })).default;
  const plan = (await import("../../../🧫️fixtures/🧊️model-catalog-plan/🔣️.json", { with: { type: "json" } })).default;
  const { packUnitsStaged } = await import("../../🧰️support/🧩️shards/🟦️.ts");
  const { stagesOf, unitsOf } = await import("../🧮️units/🟦️.ts");
  const units = unitsOf(plan.assets as never, budget);
  const unsettled = new Set(budget.unsettled);
  const count = packUnitsStaged(stagesOf(units, unsettled), budget).length;
  const tests = fileURLToPath(new URL("../..", import.meta.url));
  for (const name of readdirSync(tests)) {
    const number = /^🧊️model-catalog-shard-(\d+)$/u.exec(name);
    if (number !== null && Number(number[1]) > count) rmSync(join(tests, name), { recursive: true, force: true });
  }
  for (let n = 1; n <= count; n++) {
    const folder = join(tests, `🧊️model-catalog-shard-${n}`);
    if (!existsSync(folder)) mkdirSync(folder);
    for (const [file, text] of Object.entries(shardFiles(n))) writeFileSync(join(folder, file), text);
  }
  console.log(`${count} shard folders`);
}
