import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer';
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/series-legend.json`,'utf8'));
const schema=JSON.parse(readFileSync(`${base}/🎭️modes/👁️view/🪟️windows/🪟️main/series-legend.schema.json`,'utf8'));
const valid=new Ajv2020().compile(schema);assert(valid(fixture));
for(const value of [{...fixture,titles:['only']},{...fixture,titles:['a','b','c','d','e']},{...fixture,titles:['a','b','c','x'.repeat(65)]},{...fixture,series:[[1],[2]]},{...fixture,categories:['a']}]) assert(!valid(value));
console.log('Ajv verified bounded aligned series-legend fixture');
