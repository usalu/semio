import { createRequire } from 'node:module';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';

const require = createRequire(resolve('package.json'));
const Ajv = require('ajv');
const engine = resolve('✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine');
const schema = JSON.parse(await readFile(resolve(engine, '🔋️model/🌬️air-system-design/🧬️schema/🔣️.json'), 'utf8'));
const fixture = JSON.parse(await readFile(resolve(engine, '🌰️kernel/🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json'), 'utf8'));
const validate = new Ajv({ strict: false, strictNumbers: true }).compile(schema);
const design = fixture.designs[0];
assert.equal(validate(design), true, JSON.stringify(validate.errors));
for (const [field, value] of [['fan_efficiency', 0], ['fan_efficiency', 1.01], ['fan_pressure_pa', -1], ['heat_recovery_effectiveness', 0.96], ['terminals', []], ['cooling', { capacity_w: 1, cop: 1, sensible_heat_ratio: 1.1 }], ['heating', { source: 'HeatPump', capacity_w: 1, efficiency: 0.9 }]]) {
  assert.equal(validate({ ...design, [field]: value }), false, field);
}

for (const value of [NaN, Infinity, -Infinity]) assert.equal(validate({ ...design, minimum_supply_temperature_c: value }), false);
