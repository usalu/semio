import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {blake3} from '@noble/hashes/blake3.js';
import Ajv from 'ajv';

const path='🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/📁️fs/💽️fs-storage/📦️payload-stage.json';
const input=JSON.parse(await readFile(path,'utf8'));
const schema={type:'object',additionalProperties:false,required:['text','blake3','rangeOffset','rangeLength','rangeText'],properties:{text:{type:'string'},blake3:{type:'string',pattern:'^[a-f0-9]{64}$'},rangeOffset:{type:'integer',minimum:0},rangeLength:{type:'integer',minimum:0},rangeText:{type:'string'}}};
assert.ok(new Ajv({strict:true}).compile(schema)(input));
const bytes=Buffer.from(input.text);
assert.equal(Buffer.from(blake3(bytes)).toString('hex'),input.blake3);
assert.equal(bytes.subarray(input.rangeOffset,input.rangeOffset+input.rangeLength).toString(),input.rangeText);
console.log('filesystem payload stage oracle passed');
