import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import Ajv from 'ajv';

const path = '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧵️retained/asset-source.json';
const fixture = JSON.parse(await readFile(path, 'utf8'));
const natural = {type:'integer',minimum:0};
const schema = {type:'object',additionalProperties:false,required:['generation','revisionByte','afterPublication','cases'],properties:{generation:natural,revisionByte:natural,afterPublication:{type:'boolean'},cases:{type:'array',minItems:1,items:{type:'object',additionalProperties:false,required:['name','generation','revisionByte','sameSnapshot','index','accepted'],properties:{name:{type:'string'},generation:natural,revisionByte:natural,sameSnapshot:{type:'boolean'},index:natural,accepted:{type:'boolean'}}}}}};
assert.ok(new Ajv({strict:true}).compile(schema)(fixture));
for (const row of fixture.cases) assert.equal(row.sameSnapshot && row.generation === fixture.generation && row.revisionByte === fixture.revisionByte, row.accepted, row.name);
assert.equal(fixture.generation === fixture.generation + 1, fixture.afterPublication);
console.log('asset source qualification oracle passed');
