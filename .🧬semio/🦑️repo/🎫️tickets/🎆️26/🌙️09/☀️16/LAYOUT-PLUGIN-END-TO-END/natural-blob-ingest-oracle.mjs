import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { blake3 } from '@noble/hashes/blake3.js';
import Ajv from 'ajv';

const path='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/blob-ingest.json';
const fixture=JSON.parse(await readFile(path,'utf8'));
const row={type:'object',additionalProperties:false,required:['length','pattern','blake3'],properties:{length:{type:'integer',minimum:0},pattern:{enum:['sequence','hello']},blake3:{type:'string',pattern:'^[0-9a-f]{64}$'}}};
assert.ok(new Ajv({strict:true}).compile({type:'object',additionalProperties:false,required:['cases','chunk'],properties:{cases:{type:'array',items:row},chunk:{type:'integer',const:256}}})(fixture));
for(const test of fixture.cases){const bytes=test.pattern==='hello'?Buffer.from('hello'):Buffer.from(Array.from({length:test.length},(_,i)=>i%251));assert.equal(bytes.length,test.length);assert.equal(Buffer.from(blake3(bytes)).toString('hex'),test.blake3);const parts=[];for(let i=0;i<bytes.length;i+=fixture.chunk)parts.push(bytes.subarray(i,i+fixture.chunk));assert.deepEqual(Buffer.concat(parts),bytes)}
console.log('natural blob ingest oracle passed');
