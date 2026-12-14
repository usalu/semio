/** Seconds and findings of whole units, one after the other, in this process (no ledger): bun time-units.ts <unit id>…  one JSON line per unit; used to fit the coefficients of the estimate */
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { unitsOf, type PlanAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { unitFindings } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts";
const units = unitsOf(plan.assets as unknown as Record<string, PlanAsset>, budget);
const entries = await assetPathsFromFiles();
for (const id of process.argv.slice(2)) {
  const unit = units.find((u) => u.id === id)!;
  const { asset } = await readStreamedAsset(entries.find((e) => e.folder === unit.asset)!);
  const started = performance.now();
  const findings = await unitFindings(unit, asset);
  console.log(JSON.stringify({ unit: id, estimated: Math.round(unit.seconds), seconds: Math.round((performance.now() - started) / 100) / 10, findings: findings.length, first: findings.slice(0, 4).map((f) => f.slice(0, 300)) }));
}
process.exit(0);
