import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer';
const schema=JSON.parse(readFileSync(`${base}/🎭️modes/👁️view/🪟️windows/🪟️main/chart-gap-width.schema.json`,'utf8'));
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/chart-gap-width.json`,'utf8'));
const validate=new Ajv2020().compile(schema);assert(validate(fixture));assert(!validate({...fixture,singleRatio:0.7}));assert(!validate({...fixture,gapPercent:100}));
console.log('Ajv verified the default clustered spacing fixture');
