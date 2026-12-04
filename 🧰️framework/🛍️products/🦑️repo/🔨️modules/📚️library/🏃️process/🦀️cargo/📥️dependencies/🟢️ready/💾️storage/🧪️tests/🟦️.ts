import {test} from "bun:test";
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../../../../../🏗️build/⏱️profile/🧬️schema/🔣️.json" with {type:"json"};
import {createRepoProfileV1} from "../../../../../../🏗️build/⏱️profile/🟨️.mjs";
import {profileRegistryIntegrityV1} from "../⏱️.ts";

const require=createRequire(import.meta.url),Ajv=require("ajv"),validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Profile"});
for(const mode of ["off","json"] as const)test(`registry integrity profile ${mode}`,async()=>{
 let now=0;const profile=createRepoProfileV1({mode,now:()=>now}),operations:string[]=[];
 const result=await profile.phase(fixture.phases[0],async()=>{const rows=await profile.phase(fixture.phases[1],async()=>{operations.push("prepare");now+=2;return 3;});return profileRegistryIntegrityV1(profile,async()=>{operations.push("integrity");now+=5;return rows===3;},()=>{operations.push("flush");now+=1;});});
 assert.equal(result,true);assert.deepEqual(operations,fixture.operations);
 const summary=profile.summary();assert.equal(validate(summary),true,JSON.stringify(validate.errors));
 assert.deepEqual(summary.rows.map(row=>row.phase),mode==="off"?[]:fixture.phases);
 if(mode!=="off")assert.deepEqual(summary.rows.map(row=>row.duration),[8,2,5,1]);
});
test("flush follows a failed integrity check",async()=>{
 const profile=createRepoProfileV1(),error=Error("failure"),operations:string[]=[];
 await assert.rejects(profileRegistryIntegrityV1(profile,async()=>{operations.push("integrity");throw error;},()=>operations.push("flush")),error);
 assert.deepEqual(operations,fixture.operations.slice(1));
});
