import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import Ajv from 'ajv';

const path='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/picker-blob.json';
const law=JSON.parse(await readFile(path,'utf8'));const integer={type:'integer',minimum:0};
const entry={type:'object',additionalProperties:false,required:['name','document','generation','revisionByte','accepted'],properties:{name:{type:'string'},document:{type:'string'},generation:integer,revisionByte:integer,accepted:{type:'boolean'}}};
const schema={type:'object',additionalProperties:false,required:['document','generation','revisionByte','cases'],properties:{document:{type:'string'},generation:integer,revisionByte:integer,cases:{type:'array',items:entry}}};
assert.ok(new Ajv({strict:true}).compile(schema)(law));
for(const row of law.cases)assert.equal(row.document===law.document&&row.generation===law.generation&&row.revisionByte===law.revisionByte,row.accepted,row.name);
console.log('picker blob origin oracle passed');
