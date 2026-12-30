/** 📐 Proves that an incomplete or invalid performance result cannot stand in for a candidate benchmark. */
import assert from "node:assert/strict";
import fixture from "./xlsx-release-speed.json";
import { verifyCandidateMeasurements } from "./xlsx-release-speed-plan.ts";

const good = fixture.locales.flatMap(locale => {
  assert(locale === "en" || locale === "de");
  return fixture.rowCounts.flatMap(rows => fixture.steps.map(step => ({ locale, cells: rows * 10, step, milliseconds: 3 })));
});
assert.doesNotThrow(() => verifyCandidateMeasurements(good));
for (const rows of [
  good.slice(1),
  [good[0]!, ...good],
  [{ ...good[0]!, milliseconds: Infinity }, ...good.slice(1)],
  [{ ...good[0]!, milliseconds: -1 }, ...good.slice(1)],
  [{ ...good[0]!, step: "unmeasured" }, ...good.slice(1)]
]) assert.throws(() => verifyCandidateMeasurements(rows));
console.log("Candidate benchmark accepts complete timings and refuses five invalid reports");
