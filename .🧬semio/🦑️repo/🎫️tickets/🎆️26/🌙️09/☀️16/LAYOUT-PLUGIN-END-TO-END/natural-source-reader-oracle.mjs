import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import Ajv from 'ajv';

const path='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/source-reader.json';
const fixture=JSON.parse(await readFile(path,'utf8'));
const positive={type:'integer',minimum:1};
assert.ok(new Ajv({strict:true}).compile({type:'object',additionalProperties:false,required:['length','modulus','sha256','chunk','cuts'],properties:{length:positive,modulus:positive,sha256:{type:'string',pattern:'^[0-9a-f]{64}$'},chunk:positive,cuts:{type:'array',items:{type:'integer',minimum:0}}}})(fixture));
const bytes=Buffer.from(Array.from({length:fixture.length},(_,index)=>index%fixture.modulus));
assert.equal(createHash('sha256').update(bytes).digest('hex'),fixture.sha256);
const pieces=[];for(let start=0;start<bytes.length;start+=fixture.chunk)pieces.push(bytes.subarray(start,start+fixture.chunk));
assert.equal(pieces.length,17);assert.deepEqual(Buffer.concat(pieces),bytes);for(const cut of fixture.cuts)assert.equal(Buffer.concat(pieces.slice(0,cut)).length,Math.min(cut*fixture.chunk,bytes.length));
console.log('natural source reader oracle passed');
