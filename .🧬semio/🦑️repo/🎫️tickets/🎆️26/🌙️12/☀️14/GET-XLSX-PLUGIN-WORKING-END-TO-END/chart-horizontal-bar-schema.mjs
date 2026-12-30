import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer';
const schema=JSON.parse(readFileSync(`${base}/🎭️modes/👁️view/🪟️windows/🪟️main/horizontal-bar.schema.json`,'utf8'));
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/horizontal-bar.json`,'utf8'));
const validate=new Ajv2020().compile(schema);assert(validate(fixture.chart));const multi=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/horizontal-bar-multi.json`,'utf8'));assert(validate(multi.chart));assert(!validate({...multi.chart,additionalSeries:[[1]]}));assert(validate({...fixture.chart,reversed:true}));assert(!validate({...fixture.chart,values:[1]}));assert(!validate({...fixture.chart,values:Array(13).fill(1),categories:Array(13).fill('a')}));
console.log('Ajv verified bounded aligned horizontal-bar schema');
