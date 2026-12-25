/** 🧺️ Checks the multi-edit fixture with fast-json-patch: patching `before` with each case's mutations yields `after`, and the reverse patch restores it. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const root = new URL("../../../../../../../", import.meta.url);
const { applyPatch, compare } = createRequire(fileURLToPath(new URL("package.json", root)))("fast-json-patch");
const fixture = JSON.parse(readFileSync(new URL("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️reduce-and-helpers/🧪️tests/🧫️fixtures/🧺️multi-edit/🔣️.json", root), "utf8"));
const fields = {
  changeZoneMultiplier: ["zones", "newMultiplier", "multiplier"],
  changeZoneConditioned: ["zones", "newConditioned", "conditioned"],
  changeZoneVolume: ["zones", "newVolumeM3", "volume_m3"],
  renameZone: ["zones", "newName", "name"],
  changeThermostatZone: ["thermostats", "newZoneId", "zone_id"],
  changeThermostatHeatingThrottleRange: ["thermostats", "newHeatingThrottleRangeK", "heating_throttle_range_k"],
};
const before = { zones: fixture.before.zones, thermostats: fixture.before.thermostats };
for (const { name, expected } of fixture.cases) {
  const operations = expected.mutations.map((mutation) => {
    const [collection, argument, field] = fields[mutation.mutation];
    const index = before[collection].findIndex((row) => row.id === mutation.id);
    return { op: "replace", path: `/${collection}/${index}/${field}`, value: mutation[argument] };
  });
  const after = applyPatch(before, operations, true, false).newDocument;
  for (const [collection, rows] of Object.entries(expected.after)) assert.deepEqual(after[collection], rows, `${name}: ${collection}`);
  assert.equal(expected.undoSteps, Number(operations.length > 0), name);
  assert.ok(!(expected.refused && operations.length), name);
  assert.deepEqual(applyPatch(after, compare(after, before), true, false).newDocument, before, `${name}: undo`);
}
console.log(`${fixture.cases.length} cases agree with fast-json-patch`);
