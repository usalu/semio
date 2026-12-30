import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer';
const schema=JSON.parse(readFileSync(`${base}/🎭️modes/👁️view/🪟️windows/🪟️main/chart-fallback.schema.json`,'utf8'));
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/chart-uncached.json`,'utf8'));
const validate=new Ajv2020().compile(schema);assert(validate(fixture.chart));const sparse=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/chart-sparse-cache.json`,'utf8'));assert(validate(sparse.chart));assert(!validate({...fixture.chart,row:0}));assert(!validate({...fixture.chart,reason:'other'}));
console.log('Ajv verified bounded uncached-chart notice schema');
