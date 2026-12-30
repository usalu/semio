import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { produce } from "immer";

const root = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🌰️kernel/🌬️air-loop/🧪️tests/🧫️fixtures";
const law = JSON.parse(await readFile(`${root}/air-output-restoration.json`, "utf8"));
const fixture = JSON.parse(await readFile(`${root}/🔣️.json`, "utf8"));
const step = fixture.steps.find(item => item.name === law.step);
assert.ok(step);
const complete = step.expected.zones;
const partial = complete.slice(0, law.partialZoneIds.length);
assert.deepEqual(partial.map(zone => zone.zone_id), law.partialZoneIds);
const suspended = JSON.parse(JSON.stringify({ output: partial, staged: partial }));
const resumed = produce(suspended, draft => {
  draft.staged = draft.output.slice();
  draft.staged.push(...complete.slice(draft.output.length));
  draft.output = draft.staged;
  draft.staged = [];
});
assert.deepEqual(resumed.output.map(zone => zone.zone_id), law.completedZoneIds);
assert.deepEqual(resumed.output, complete);
const cancelled = produce(suspended, draft => { draft.staged = []; draft.output = []; });
assert.deepEqual(cancelled.output.map(zone => zone.zone_id), law.cancelledZoneIds);
assert.deepEqual(suspended.output, partial);
console.log("central air restoration law passed");
