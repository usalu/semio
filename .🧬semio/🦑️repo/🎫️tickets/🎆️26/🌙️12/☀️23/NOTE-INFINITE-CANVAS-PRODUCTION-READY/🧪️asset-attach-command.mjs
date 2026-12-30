import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import assert from "node:assert/strict";
import Ajv from "ajv";
const read = name => JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
const schema=read("🧬️asset-attach-command.schema.json"),fixture=read("🧫️asset-attach-command.json"),validate=new Ajv({strict:true}).compile(schema);
const bytes=Buffer.from([1,2,3,4]);
assert.equal(createHash("sha256").update(bytes).digest("hex"),fixture.base.source.sha256);
function oracle(command,scenario) {
 const before={assets:{},block:structuredClone(command.target),published:0};
 const after=structuredClone(before);
 const current=fixture.witness.current;
 if(command.owner.handle!==current.handle || fixture.witness.sourceOwners[command.source.handle]!==current.handle)return {result:"refused",before,after};
 if(scenario==="cancelled")return {result:"cancelled",before,after};
 if(["retired-owner","locked","missing-target","short-source","wrong-digest","budget-denied"].includes(scenario))return {result:"refused",before,after};
 const authoritative=structuredClone(command.target.expectedState);
 if(scenario==="changed-state")authoritative.name+=" changed";
 if(!isDeepStrictEqual(authoritative,command.target.expectedState))return {result:"conflict",before,after};
 const newAsset="committed-asset";
 after.assets[newAsset]={sha256:command.source.sha256,size:command.source.size,mime:command.source.mime};
 const state={asset:newAsset,name:command.source.name,mime:command.source.mime};
 after.block.expectedState=command.target.widget==="note.file"?{...state,size:command.source.size}:{...state,media:command.source.mime.split("/")[0]};
 after.published=1;return {result:"committed",before,after};
}
for(const row of fixture.cases){
 const command={...structuredClone(fixture.base),...structuredClone(row.change)};
 const valid=validate(command);assert.equal(valid,row.valid,`${row.name}: ${JSON.stringify(validate.errors)}`);
 if(!valid){assert.equal(row.result,"invalid");continue}
 assert(!JSON.stringify(command).includes(bytes.toString("base64")),row.name);
 const result=oracle(command,row.scenario);assert.equal(result.result,row.result,row.name);
 if(result.result!=="committed")assert.deepEqual(result.after,result.before,row.name);
 else {assert.equal(result.after.block.blockId,command.target.blockId,row.name);assert.equal(result.after.published,1,row.name);assert.equal(result.after.assets["committed-asset"].sha256,command.source.sha256,row.name)}
}
const max=structuredClone(fixture.base);max.source.size=135275;assert(validate(max),JSON.stringify(validate.errors));max.source.size=0;assert(!validate(max));
console.log(`AJV and reference oracle validated ${fixture.cases.length} proposed cases; byte bound 135275`);
