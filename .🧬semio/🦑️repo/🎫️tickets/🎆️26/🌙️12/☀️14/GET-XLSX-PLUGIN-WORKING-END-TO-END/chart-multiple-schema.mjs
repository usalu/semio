import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer';
const schema=JSON.parse(readFileSync(`${base}/🎭️modes/👁️view/🪟️windows/🪟️main/chart-multiple.schema.json`,'utf8'));
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/chart-multiple.json`,'utf8'));
const validate=new Ajv2020().compile(schema);assert(validate({items:fixture.expected,more:fixture.more,scanTruncated:fixture.scanTruncated}));assert(!validate({items:[...fixture.expected,fixture.expected[0]],more:true,scanTruncated:false}));assert(!validate({items:[{...fixture.expected[0],row:0}],more:false,scanTruncated:false}));
console.log('Ajv verified bounded chart preview sequence');
