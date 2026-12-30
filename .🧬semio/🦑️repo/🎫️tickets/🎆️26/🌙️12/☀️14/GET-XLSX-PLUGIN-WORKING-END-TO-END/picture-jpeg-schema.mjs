import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer';
const fixture=JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/picture-jpeg.json`,'utf8'));
const schema=JSON.parse(readFileSync(`${base}/🎭️modes/👁️view/🪟️windows/🪟️main/picture-jpeg.schema.json`,'utf8'));
const validate=new Ajv2020().compile(schema);assert(validate(fixture));assert(!validate({...fixture,width:0}));assert(!validate({...fixture,width:4097}));assert(!validate({...fixture,mime:'image/png'}));
console.log('JPEG preview neutral fixture and bounds validated with Ajv');
