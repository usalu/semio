import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
const file = resolve('✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🌰️kernel/🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json');
const fixture = JSON.parse(await readFile(file, 'utf8'));
const design = fixture.designs[0];
const model = fixture.model;
const loop = model.air_loops.find(row => row.id === design.air_loop_id);
const valid = terminals => {
  const ids = terminals.map(row => row.zone_id);
  return ids.length > 0 && ids.length === loop.terminal_zone_ids.length && new Set(ids).size === ids.length && ids.every(id => model.zones.some(zone => zone.id === id) && loop.terminal_zone_ids.includes(id));
};
assert.ok(valid(design.terminals));
for (const refusal of fixture.refusals.filter(row => row.field === 'terminals' && row.code === 'air-design-terminals')) assert.equal(valid(refusal.value), false);
