import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { unitsOf, peakMegabytes } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { unitFindings } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts";
import { freeBytes, reservedByOthers } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/💾️disk/🟦️.ts";
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
const id = process.env.ASSET!;
const entry = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
const { asset } = (await readStreamedAsset(entry)) as any;
const list = unitsOf((plan as any).assets, budget as any).filter((u) => u.asset === id);
for (const unit of list) {
  const need = peakMegabytes(unit, (plan as any).assets[id], budget as any);
  console.log("PROFILE unit", unit.id, "peakMB", need, "freeMB", Math.floor(freeBytes() / 1e6), "reservedByOthersMB", Math.floor(reservedByOthers() / 1e6));
  const t = performance.now();
  const f = await unitFindings(unit, asset);
  console.log("PROFILE done", unit.id, "s", Math.round((performance.now() - t) / 100) / 10, "rssMB", Math.round(process.memoryUsage().rss / 1e6), "findings", JSON.stringify(f).slice(0, 1500));
}
