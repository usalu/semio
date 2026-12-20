import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostWardenGrantsV1} from "../../🛡️warden/🔁️loop/🟦️.ts";
import {committedHostMegabytesV1,hostChargeViewV1,type HostGrantV1,type HostSampleV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import embedded from "../../🧬️schema/🗜️runtime/🔣️.json" with {type:"json"};
import baseline from "../🧫️fixtures/🔣️.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};
import grantSchemaCases from "./grant-schema.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("an unknown footprint keeps its full booking until a fresh estimate arrives",()=>{
 const now=100000;
 const options={afterMilliseconds:500,keepBasisPoints:0,keepMegabytes:256};
 const policy={...baseline.policy,memory:{...baseline.policy.memory,rampMilliseconds:1000,unobserved:options}} as Parameters<typeof hostChargeViewV1>[0];
 const host:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:100,openFilesMaximum:245760,attachedImages:null};
 const db=new Database(":memory:");
 const ajv=new Ajv({strict:false});
 const validate=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Grant"});
 const validateEmbedded=ajv.compile({definitions:embedded.definitions,$ref:"#/definitions/Grant"});
 try{
  for(const entry of rows){
   const grant:HostGrantV1={id:"footprint-grant1",operation:entry.operation,jobs:1,cpu:1,reservedMegabytes:1024,admittedAtMs:entry.aged?now-10000:now,pid:1,startMs:10,bootAtMs:1,observedMegabytes:entry.observed,retainReservation:entry.retained,...entry.unknown?{footprintUnknown:true}:{}};
   const charge=hostChargeViewV1(policy,host,[grant],now);
   expect(validate(grant),entry.id).toBe(true);
   expect(validateEmbedded(grant),entry.id).toBe(true);
   if(entry.unknown)expect(validate({...grant,observedMegabytes:1}),entry.id).toBe(false);
   const answer=db.query("select case when ? then ? else ? end as megabytes").get(Number(entry.unknown),1024,options.keepMegabytes);
   expect(answer,entry.id).toEqual({megabytes:entry.expected});
   expect(committedHostMegabytesV1(policy,grant,now),entry.id).toBe(entry.expected);
   expect(charge.reservationOf(grant),entry.id).toBe(entry.expected);
   expect(charge.unrealizedOf(grant),entry.id).toBe(entry.expected);
  }
 }finally{db.close();}
});

test("the Warden charges the current serving phase and retains a failed sample's booking",()=>{
 const now=100000;
 const policy={...baseline.policy,memory:{...baseline.policy.memory,serving:{afterMilliseconds:500,keepBasisPoints:12500,keepMegabytes:384}}} as Parameters<typeof hostChargeViewV1>[0];
 const directory=mkdtempSync(join(tmpdir(),"footprint-charge-")),grants=join(directory,"grants"),ward=join(directory,"warden");
 try{
  mkdirSync(grants);
  mkdirSync(ward);
  const grant={id:"serving-grant-01",operation:"interactive-service",jobs:1,cpu:1,reservedMegabytes:1024,admittedAtMs:now-10000,pid:101,startMs:10,bootAtMs:1,observedMegabytes:300,retainReservation:true as const,priority:"interactive"};
  const put=(suffix:string,row:unknown)=>writeFileSync(join(grants,grant.id+suffix),JSON.stringify(row));
  const read=()=>readHostWardenGrantsV1(ward,{policy,nowMs:now})[0]?.reservedMegabytes;
  put(".json",grant);
  put(".ladder",{servingSinceMs:now-1000});
  expect(read()).toBe(384);
  put(".json",{...grant,rebuildBookedAtMs:now-25});
  expect(read()).toBe(1024);
  put(".json",{...grant,footprintUnknown:true,observedMegabytes:null});
  put(".stats",{observations:10,peakMegabytes:300,deviationMegabytes:0});
  expect(read()).toBe(1024);
 }finally{rmSync(directory,{recursive:true,force:true});}
});


test("unknown footprint grants match both schema validators",()=>{
 for(const root of [schema,embedded]){
  const validate=new Ajv({strict:false,allowUnionTypes:true}).compile({definitions:root.definitions,$ref:"#/definitions/Grant"});
  for(const row of grantSchemaCases){
   const grant={id:"footprint-grant1",operation:"command",jobs:1,cpu:1,reservedMegabytes:1024,admittedAtMs:1000,observedMegabytes:row.observed,pid:1,startMs:10,bootAtMs:1,...row.unknown===null?{}:{footprintUnknown:row.unknown}};
   expect(validate(grant),row.name).toBe(row.valid);
   expect(validateJsonSchemaSubset(root.definitions.Grant,grant,root).length===0,row.name).toBe(row.valid);
  }
 }
});
