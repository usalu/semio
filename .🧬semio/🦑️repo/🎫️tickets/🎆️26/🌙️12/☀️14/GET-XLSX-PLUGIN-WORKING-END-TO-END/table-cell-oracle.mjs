import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
import { tableCellPickV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/📊️table-window/table-cell-pick.ts';
const base = '🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick';
const fixture = JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/table-cell-pick.json`, 'utf8'));
const validate = new Ajv2020().compile(JSON.parse(readFileSync(`${base}/🔣️.schema.json`, 'utf8')));
for (const { id, ...expected } of fixture.cases) { assert(validate(expected)); assert.deepEqual(tableCellPickV1(id), expected); }
for (const id of fixture.invalid) assert.equal(tableCellPickV1(id), null, id);
console.log(`Validated ${fixture.cases.length} addressed cells and ${fixture.invalid.length} rejected identifiers`);
