/** Prints the packing of the model sweep: bun shards.ts [targetSeconds]  (one line per shard: seconds, unit ids) */
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import { packUnitsStaged } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧩️shards/🟦️.ts";
import { stagesOf, unitsOf, type PlanAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
const b = { ...budget, targetSeconds: Number(process.argv[2] ?? budget.targetSeconds) };
const units = unitsOf(plan.assets as Record<string, PlanAsset>, b);
const unsettled = new Set(b.unsettled);
const shards = packUnitsStaged(stagesOf(units, unsettled), b);
const by = new Map(units.map((u) => [u.id, u]));
console.log(`units ${units.length} shards ${shards.length} total ${units.reduce((s, u) => s + u.seconds, 0).toFixed(0)} s, split: ${[...new Set(units.filter((u) => u.group !== null).map((u) => u.asset))].join(" ")}`);
shards.forEach((ids, i) => console.log(`${i + 1}\t${ids.reduce((s, id) => s + by.get(id)!.seconds, 0).toFixed(0)}\t${ids.length}\t${ids.slice(0, 4).join(",")}${ids.length > 4 ? ",…" : ""}`));
