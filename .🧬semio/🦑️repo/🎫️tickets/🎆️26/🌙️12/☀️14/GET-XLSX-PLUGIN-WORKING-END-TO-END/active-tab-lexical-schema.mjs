import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📘️workbook';
const schema=JSON.parse(readFileSync(`${base}/active-tab-lexical.schema.json`,'utf8'));
const fixture=JSON.parse(readFileSync(`${base}/active-tab-lexical.json`,'utf8'));
const valid=new Ajv2020().compile(schema);assert(valid(fixture));
assert(!valid({...fixture,cases:[{...fixture.cases[0],parsed:4294967296}]}));
console.log('Ajv verified active-tab lexical cases');
