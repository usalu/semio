import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { unitsOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { unitFindings } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts";
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
const ids = (process.env.ASSETS ?? "").split(",");
const entries = (await assetPathsFromFiles()).filter((e) => ids.includes(e.folder));
const list = unitsOf((plan as any).assets, budget as any);
for (const entry of entries) {
  const { asset } = (await readStreamedAsset(entry)) as any;
  for (const unit of list.filter((u) => u.asset === entry.folder)) console.log("FINDINGS", unit.id, JSON.stringify(await unitFindings(unit, asset)));
}
