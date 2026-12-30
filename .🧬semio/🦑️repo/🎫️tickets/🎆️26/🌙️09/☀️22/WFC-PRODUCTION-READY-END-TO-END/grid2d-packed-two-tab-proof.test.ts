/** 🧪️ Validate neutral handover cases independently with Ajv and SQLite JSON. */
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv';
import {twoTabProof,type Handover} from './grid2d-packed-two-tab-proof.ts';
const input=JSON.parse(await readFile(new URL('./grid2d-packed-two-tab-cases.json',import.meta.url),'utf8'));
const valid=new Ajv().compile({type:'object',required:['schema','tileId','cases'],properties:{schema:{const:'semio.wfc.two-tab/v1'},tileId:{type:'string',minLength:1},cases:{type:'array',minItems:4,items:{type:'object',required:['id','firstBefore','secondBefore','firstAfter','secondAfter','before','edited','reopened','ok'],properties:{id:{type:'string'},firstBefore:{enum:['editor','viewer']},secondBefore:{enum:['editor','viewer']},firstAfter:{enum:['editor','viewer']},secondAfter:{enum:['editor','viewer']},before:{type:'object'},edited:{type:'object'},reopened:{type:'object'},ok:{type:'boolean'}}}}}});
assert.ok(valid(input),JSON.stringify(valid.errors));
const db=new Database(':memory:');
const query=db.query(`SELECT CASE WHEN json_extract(?1,'$.firstBefore')='editor' AND json_extract(?1,'$.secondBefore')='viewer' AND json_extract(?1,'$.firstAfter')='viewer' AND json_extract(?1,'$.secondAfter')='editor' AND (SELECT count(*) FROM json_each(?1,'$.before.tiles') WHERE json_extract(value,'$.id')=?2)=0 AND (SELECT count(*) FROM json_each(?1,'$.edited.tiles') WHERE json_extract(value,'$.id')=?2)=1 AND EXISTS(SELECT 1 FROM json_each(?1,'$.edited.pinned') WHERE json_extract(value,'$.x')=0 AND json_extract(value,'$.y')=0 AND json_extract(value,'$.tileId')=?2) AND json(json_extract(?1,'$.edited'))=json(json_extract(?1,'$.reopened')) THEN 1 ELSE 0 END AS ok`);
for(const c of input.cases){assert.equal(twoTabProof(c as Handover,input.tileId),c.ok,c.id); assert.equal((query.get(JSON.stringify(c),input.tileId) as {ok:number}).ok,Number(c.ok),c.id)}
db.close(); console.log(JSON.stringify({cases:input.cases.length,oracle:'SQLite JSON',schema:'Ajv',result:'passed'}));
