import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin';
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/viewer-visible-sheets.json`,'utf8'));
const schema=JSON.parse(readFileSync(`${base}/viewer-visible-sheets.schema.json`,'utf8'));
const valid=new Ajv2020().compile(schema);assert(valid(fixture));
assert(!valid({...fixture,sheets:[{...fixture.sheets[0],state:'unknown'}]}));
console.log('Ajv verified viewer visibility fixture');
