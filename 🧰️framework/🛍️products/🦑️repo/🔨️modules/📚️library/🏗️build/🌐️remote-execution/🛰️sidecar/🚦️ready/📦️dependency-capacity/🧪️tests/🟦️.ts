import {expect,test} from "bun:test";
import Ajv from "ajv";
import {resolve} from "node:path";
import {emptyReadyStateV1,READY_STAGES_V1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";
import {dependencyCapacityEvidenceV1,dependencyCapacityFitsV1} from "../🟦️.ts";
import {nativeDirectoryCapacityRefusalV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {faultDetailLineV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import schema from "../🔣️.json" with {type:"json"};
import fixtures from "./🔣️.json" with {type:"json"};

const root=resolve("workspace/.cache/b/d/m"),proof={root,usedBytes:fixtures.usedBytes,requestBytes:0 as const,maximumPhysicalBytes:fixtures.capBytes};
const lineOf=(cause:Readonly<{root:string;usedBytes:number;requestBytes:number;maximumPhysicalBytes:number}>)=>faultDetailLineV1(nativeDirectoryCapacityRefusalV1({partition:cause.root,capacityBytes:cause.maximumPhysicalBytes,measuredBytes:cause.usedBytes,requestBytes:cause.requestBytes}));
const line=lineOf(proof),ajv=new Ajv({strict:true}),validate=ajv.compile({...schema,$ref:"#/definitions/Observation"});

test("the dependency hold accepts authoritative typed detail for its own over-cap root",()=>{
 expect(dependencyCapacityEvidenceV1([line],root)).toEqual({...proof,line});
 expect(dependencyCapacityEvidenceV1(["Directory partition capacity exceeded"],root)).toBeUndefined();
 expect(dependencyCapacityEvidenceV1([line],root+"-other")).toBeUndefined();
 expect(dependencyCapacityEvidenceV1([lineOf({...proof,requestBytes:1})],root)).toBeUndefined();
 expect(dependencyCapacityEvidenceV1([lineOf({...proof,usedBytes:proof.maximumPhysicalBytes})],root)).toBeUndefined();
});

for(const fixture of fixtures.cases)test(fixture.name,()=>{
 if(fixture.observation!==null)expect(validate(fixture.observation)).toBeTrue();
 expect(dependencyCapacityFitsV1(fixture.observation??undefined,fixtures.failedAtMs,fixtures.nowMs)).toBe(fixture.fits);
});

function world(failed:boolean,resume=false){
 const stages=READY_STAGES_V1.filter(row=>row.name==="dependencies"),controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[];
 const digest="a".repeat(64),at=fixtures.failedAtMs,held={...emptyReadyStateV1(),stages:{dependencies:{digest:"c".repeat(64),doneMs:at-1000}},readyMs:at-1000,attempts:54,failure:{digest:"b".repeat(64),stage:"dependencies",attempts:54,exit:1,code:"stage-failed" as const,nextAttemptMs:at,atMs:at,tail:[line]}};
 let now=fixtures.nowMs,runs=0,sweeps=0,reads=0,marker=failed,state:ReadyLocalStateV1=failed?held:emptyReadyStateV1();
 const ports:ReadyPortsV1={
  stages,server:false,now:()=>now,jitter:0,cores:4,sleep:async ms=>{now+=ms;if(now>fixtures.nowMs+7_200_000)controller.abort();},
  digests:async()=>({digest,stages:[{name:"dependencies",digest}]}),
  state:{read:()=>state,write:value=>{state=value;}},marker:{exists:()=>marker,write:()=>{marker=true;}},
  repoPresent:()=>true,human:()=>false,memory:()=>({availableMegabytes:10000,ok:true}),
  lease:{acquire:()=>"own",renew:()=>true,release:()=>{},peek:()=>"free",holder:()=>undefined},
  dependencyCapacity:{root,read:async()=>{
   reads++;
   if(!failed||reads===2&&!resume)controller.abort();
   return reads===1?undefined:{bytes:fixtures.capBytes,atMs:now,maximumPhysicalBytes:fixtures.capBytes};
  }},
  sweep:async()=>{sweeps++;return{fits:true,consumers:[]};},
  run:async()=>{
   runs++;
   if(failed)controller.abort();
   return {exit:1,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:512,tail:[line,"ENOSPC"]};
  },
  status:{update:patch=>{updates.push(patch);}},say:()=>{},
 };
 return{ports,controller,updates,reads:()=>reads,runs:()=>runs,sweeps:()=>sweeps,state:()=>state};
}

test("new dependency overage persists without sweeping or immediately relaunching the stage",async()=>{
 const w=world(false);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.runs()).toBe(1);
 expect(w.sweeps()).toBe(0);
 expect(w.state().failure?.code).toBe("dependency-capacity");
 expect(w.state().failure?.tail).toContain(line);
});

test("a persisted quota proof survives source churn and parks an unchanged stage",async()=>{
 const w=world(true);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.state().failure?.code).toBe("dependency-capacity");
 expect(w.reads()).toBe(2);
 expect(w.runs()).toBe(0);
 expect(w.updates.some(row=>row.refusal?.code==="dependency-capacity"&&row.nextAttemptMs===null)).toBeTrue();
});

test("the stage resumes after a later owned measurement fits",async()=>{
 const w=world(true,true);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.reads()).toBe(2);
 expect(w.runs()).toBe(1);
 expect(w.sweeps()).toBe(0);
});
