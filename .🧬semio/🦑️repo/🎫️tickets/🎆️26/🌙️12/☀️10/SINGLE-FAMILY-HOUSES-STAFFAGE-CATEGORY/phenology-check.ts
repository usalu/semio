/** 🌱️ Bounded house phenology against d3-array and the JSON schemas. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020";
import { sum } from "d3-array";
import { getHouseSite, housePhenologyShift, housePlantSeasonAtDay } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";

const folder = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context");
const json = (path: string) => JSON.parse(readFileSync(resolve(folder, path), "utf8"));
const profiles = json("🔣️.json");
const ajv = new Ajv2020();
const validateSites = ajv.compile(json("🧬️schema/🔣️.json"));
assert.ok(validateSites(profiles), JSON.stringify(validateSites.errors));
const schema = json("🧬️schema/🔣️phenology.schema.json");
const validateState = ajv.compile({ ...schema, $ref: "#/$defs/state" });
const year = (meanC: number) => Array.from({ length: 365 }, () => ({ meanC }));
const scenarios = [[91, 10, 10], [91, 10, 12], [91, 10, 8], [120, 3, 8]] as const;
const compare = scenarios.map(([start, normal, actual]) => {
  const target = sum(year(normal).slice(0, start), ({ meanC }) => Math.max(0, meanC - 5));
  const candidates = Array.from({ length: Math.min(365, start + 28) - Math.max(1, start - 28) + 1 }, (_, index) => Math.max(1, start - 28) + index);
  const nearest = target <= 0 ? start : candidates.sort((a, b) => Math.abs(sum(year(actual).slice(0, a), x => Math.max(0, x.meanC - 5)) - target) - Math.abs(sum(year(actual).slice(0, b), x => Math.max(0, x.meanC - 5)) - target) || Math.abs(a - start) - Math.abs(b - start) || a - b)[0]!;
  const result = housePhenologyShift(start, { normal: year(normal), actual: year(actual) });
  assert.equal(result, nearest - start);
  return result;
});
for (const id of Object.keys(profiles)) {
  const site = getHouseSite(id)!;
  for (const plant of Object.values(site.garden.plants)) for (let day = 1; day <= 365; day++) {
    const state = housePlantSeasonAtDay(site, plant, day);
    assert.ok(validateState(state), JSON.stringify(validateState.errors));
    assert.equal(state.flowering, state.flowerProgress > 0);
    if (plant.habit === "evergreen") assert.equal(state.foliage, 1);
  }
}
const site = getHouseSite("slope-cantilever-house")!;
assert(housePlantSeasonAtDay(site, site.garden.plants.flower, 90).flowering);
assert.equal(housePlantSeasonAtDay(site, site.garden.plants.flower, 210).foliage, 0);
console.log(JSON.stringify({ houses: Object.keys(profiles).length, dailyStates: Object.keys(profiles).length * 6 * 365, independentShifts: compare }));
