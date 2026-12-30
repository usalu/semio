/** 🔎️ Prints every finding of the model audit of published assets, which the sweep truncates in its assertion: `$BUN findings.ts <slug>...` runs the whole-asset unit of each.
 *
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts — `unitFindings`
 */
import { join, resolve } from "node:path";

const STAFFAGE = resolve(import.meta.dir, "../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const { assetPathsFromFiles, readStreamedAsset } = await import(join(STAFFAGE, "🔨️modules/🗂️catalog/📥️files/🟦️.ts"));
const { unitFindings } = await import(join(STAFFAGE, "🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts"));

const entries = await assetPathsFromFiles();
for (const slug of process.argv.slice(2)) {
  const { asset } = await readStreamedAsset(entries.find((e: { folder: string }) => e.folder === slug));
  const findings: string[] = await unitFindings({ id: slug, asset: slug, seconds: 0, group: null, rest: true, zip: false }, asset);
  console.log(`${slug}: ${findings.length} findings\n${findings.join("\n")}`);
}
