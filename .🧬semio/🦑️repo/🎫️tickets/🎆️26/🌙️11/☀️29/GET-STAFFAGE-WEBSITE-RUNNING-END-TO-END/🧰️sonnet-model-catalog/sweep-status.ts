/** Status of the sweep: bun sweep-status.ts  (units green and red, seconds against the estimate, projected time of the rest) */
import { readFileSync, existsSync } from "node:fs";
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import { unitsOf, type PlanAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { readLedger } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/📒️ledger/🟦️.ts";
const ledger = readLedger(process.argv[2]!);
const units = unitsOf(plan.assets as Record<string, PlanAsset>, budget);
const done = units.filter((u) => ledger.has(u.id));
const red = done.filter((u) => ledger.get(u.id)!.verdict === "red");
const actual = done.reduce((s, u) => s + ledger.get(u.id)!.seconds, 0), estimated = done.reduce((s, u) => s + u.seconds, 0);
const ratio = estimated > 0 ? actual / estimated : 1;
const rest = units.filter((u) => !ledger.has(u.id)).reduce((s, u) => s + u.seconds, 0);
console.log(JSON.stringify({ units: units.length, run: done.length, red: red.map((u) => u.id), actualSeconds: Math.round(actual), estimatedSeconds: Math.round(estimated), ratio: Math.round(ratio * 100) / 100, restEstimatedSeconds: Math.round(rest), projectedRestHours: Math.round((rest * ratio) / 360) / 10 }));
if (!existsSync(process.argv[2]!)) console.log("no ledger yet");
