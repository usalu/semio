import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {classifyOffloadInfrastructureV1,offloadPinRelocatableV1,OFFLOAD_RETRY_V1} from "../🩺️failure/🟦️.ts";
import {markOffloadWorkerUnhealthyV1,offloadRecorderV1} from "../🟦️.ts";
import {offloadPlatformV1} from "../📜️action/🟦️.ts";
import {remoteExecutionAvoidV1,remoteExecutionMatchPropertiesV1,remoteExecutionPlatformMatchesV1} from "../../🟦️.ts";
import {readOffloadReasonCountersV1} from "../📊️counters/🟦️.ts";
import fixture from "./infrastructure-retry.json" with {type:"json"};

test("the independent JSON schema accepts the closed retry cases",()=>{
 const validate=new Ajv().compile({type:"object",additionalProperties:false,required:["version","classification","pin"],properties:{version:{const:1},classification:{type:"array",items:{type:"object",required:["id","action","cause"],properties:{id:{type:"string"},exitCode:{type:"integer"},detail:{type:"string"},action:{enum:["retry-elsewhere","mark-unhealthy","local"]},cause:{enum:["worker-killed","worker-restart","not-runnable","other"]}}}},pin:{type:"array",items:{type:"object",required:["reason","relocatable"],properties:{reason:{type:"string"},relocatable:{type:"boolean"}}}}}});
 expect(validate(fixture)).toBe(true);
 expect(validate({...fixture,unknown:true})).toBe(false);
});

for(const row of fixture.classification)test(`infrastructure cause: ${row.id}`,()=>{
 const verdict=classifyOffloadInfrastructureV1({...("exitCode" in row)?{exitCode:row.exitCode}:{},...("detail" in row)?{detail:row.detail}:{}});
 expect(verdict).toEqual({cause:row.cause as never,action:row.action as never});
});

for(const row of fixture.pin)test(`a failed pin on ${row.reason} ${row.relocatable?"falls back to any eligible worker":"is not offered elsewhere"}`,()=>{
 expect(offloadPinRelocatableV1(row.reason as never)).toBe(row.relocatable);
});

test("the avoid property names workers, is a control property and never matches a worker",()=>{
 const platform=offloadPlatformV1([],{commit:"c",host:"aarch64-apple-darwin",digest:"d",targets:[]} as never,undefined,"origin",0,{queue:true,avoid:["w2","w1","w1"]});
 expect(remoteExecutionAvoidV1(platform)).toEqual(["w1","w2"]);
 expect(remoteExecutionMatchPropertiesV1(platform).some(row=>row.name==="semio-avoid")).toBe(false);
 expect(remoteExecutionPlatformMatchesV1(platform,remoteExecutionMatchPropertiesV1(platform))).toBe(true);
 expect(remoteExecutionAvoidV1([])).toEqual([]);
});

test("a deferred outcome is handed back unsettled: nothing is counted until the last round settles it",()=>{
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-defer-")));
 try{
  const environment={SEMIO_UNIT_CACHE_WORKSPACE_ROOT:root,SEMIO_OFFLOAD:"pin:wZ"};
  const deferred=offloadRecorderV1({root,crate:"c",key:null,environment,defer:()=>true}),given=deferred.local("infrastructure","exit 137");
  expect(deferred.settle(given)).toBe(given);
  expect(readOffloadReasonCountersV1(root)).toEqual({});
  const final=offloadRecorderV1({root,crate:"c",key:null,environment});
  expect(final.settle(final.local("infrastructure","exit 137"))).toMatchObject({reason:"pin-failed"});
  expect(OFFLOAD_RETRY_V1.maximumRounds).toBeGreaterThan(1);
  markOffloadWorkerUnhealthyV1(root,"w1");
 }finally{rmSync(root,{recursive:true,force:true});}
});
