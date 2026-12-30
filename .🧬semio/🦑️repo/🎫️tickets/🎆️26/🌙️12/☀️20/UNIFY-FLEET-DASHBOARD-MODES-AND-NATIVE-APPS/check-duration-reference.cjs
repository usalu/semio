const assert = require("node:assert/strict");
const path = require("node:path");
const Ajv = require("ajv");
const fixture = require(path.resolve(__dirname, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/build-durations.json"));
const ajv = new Ajv();
assert.ok(ajv.validate({
  type:"object", additionalProperties:{type:"object", required:["medianMs","p90Ms","count","lastAtMs","source"], properties:{
    medianMs:{type:"integer", minimum:1},p90Ms:{type:"integer", minimum:1},count:{type:"integer", minimum:1},lastAtMs:{type:"integer", minimum:1},source:{const:"cargo-timings"},
  }},
}, fixture.expectedEstimates), JSON.stringify(ajv.errors));

const intervals = fixture.cargoUnits.filter(unit => unit.duration > 0 && !/build script|\(check\)/.test(unit.target));
const measured = Object.fromEntries(fixture.projects.map(({id}) => {
  const ticks = new Set();
  for (const {start, duration} of intervals.filter(unit => unit.name === id)) {
    for (let tick = Math.round(start * 1000); tick < Math.round((start + duration) * 1000); tick++) ticks.add(tick);
  }
  return [id,ticks.size];
}));
assert.deepEqual(measured,fixture.expectedCargoMs);
console.log("Cargo duration fixture matches schema and independent interval coverage");
