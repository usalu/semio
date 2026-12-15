import { unitsOf, stagesOf } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { packUnitsStaged } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧩️shards/🟦️.ts";
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
const list = unitsOf((plan as any).assets, budget as any);
const shards = packUnitsStaged(stagesOf(list, new Set(budget.unsettled)), budget);
console.log("SHARDS", shards.length, "UNITS", list.length);
