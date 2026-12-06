/** 🗓 Replay the exact Cargo entrypoint against a real isolated Build scheduler event store. */
import assert from "node:assert/strict";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import fixture from "./cargo-metadata-scheduler.json";

const [source,scratch,expected,workspace]=process.argv.slice(2);
assert.ok(source && scratch && workspace && (expected==="before"||expected==="after"));
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const framework="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
const load=(path:string)=>import(pathToFileURL(join(source,path)).href);
const [{withBuildCapacityV1},{SCHEDULER_POLICY_V1,decideSubmitV1},{createFileSchedulerStoreV1},{BUILD_HOST_CAPACITY_POLICY_V1},{recordHostPhasesV1,updateHostEstimateStoreV1}]=await Promise.all([
 load(build+"/🌡️host-capacity/🟦️.ts"),
 load(build+"/🗓️scheduler/🟦️.ts"),
 load(build+"/🗓️scheduler/💾️store/🟦️.ts"),
 load(build+"/🌡️host-capacity/🎛️control/🟦️.ts"),
 load(framework),
]);
const document=JSON.parse(readFileSync(join(source,build,"🗓️scheduler/🧬️schema/🔣️.json"),"utf8"));
const validRequest=new Ajv({strict:false}).compile({definitions:document.definitions,$ref:"#/definitions/JobRequest"});
const temporary=mkdtempSync(join(scratch,"cos-")),work=join(temporary,"w"),capacity=join(temporary,"cap");
const oracle=new Database(":memory:");
const admission=oracle.query("SELECT CASE WHEN ?1 <= ?2 THEN 'running' ELSE 'queued' END AS status");
try{
 mkdirSync(work);mkdirSync(capacity);
 const manifest=join(work,"Cargo.toml"),manifestText="[workspace]\n[package]\nname='inspection'\nversion='1.0.0'\nedition='2021'\n";
 writeFileSync(manifest,manifestText);
 const now=Date.now();
 for(let index=0;index<10;index++)
  await updateHostEstimateStoreV1(capacity,BUILD_HOST_CAPACITY_POLICY_V1,(store:unknown)=>
   recordHostPhasesV1(BUILD_HOST_CAPACITY_POLICY_V1,store,["phase:compile"],"scheduler",fixture.compilePeakMiB,
    {jobs:1,peakMegabytes:fixture.compilePeakMiB,activeMilliseconds:1000,peakAtMilliseconds:0,endedAtMs:now,keepPeak:true}),{now:()=>now});
 const env={HOME:temporary,USERPROFILE:temporary,SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY_DIRECTORY:capacity};
 const graph={directories:new Map(),byDirectory:new Map(),dependencies:new Map(),reverse:new Map(),workspaces:new Map(),owners:new Map()};
 const cases=[...fixture.cases,fixture.cases[0]!,fixture.cases[0]!];
 const exactKeys:string[]=[];
 for(const [index,entry] of cases.entries()){
  if(index===cases.length-1)writeFileSync(manifest,manifestText.replace("1.0.0","2.0.0"));
  const admissions:Record<string,unknown>[]=[];
  const file=join(temporary,`schedule-${index}`);
  const store=createFileSchedulerStoreV1(file,SCHEDULER_POLICY_V1,{
   host:()=>({budgetMegabytes:fixture.compilePeakMiB+fixture.availableMiB,availableMegabytes:fixture.availableMiB+SCHEDULER_POLICY_V1.availableHeadroomMegabytes}),
   onEvents:(events:Record<string,unknown>[])=>{admissions.push(...events);},
  });
  const blocking={id:"existing-build",key:"existing-build",agent:"existing-build",class:"compile",priority:"agent",depth:0,workspace:work,
   estimate:{class:"phase:compile",floorMegabytes:fixture.compilePeakMiB,limitMegabytes:fixture.compilePeakMiB}};
  await store.transact((state:unknown,at:number)=>{const decision=decideSubmitV1(SCHEDULER_POLICY_V1,state,blocking,at);return{events:decision.events,result:undefined};});
  const held=Error("Observe the actual application scheduler before any host grant");
  const observing={...store,transact:async(...args:unknown[])=>{
   const value=await store.transact(...args);
   if(args[2]==="submit")throw held;
   return value;
  }};
  await assert.rejects(withBuildCapacityV1(["cargo",...entry.arguments],{...env},async()=>{throw Error("Unexpected body");},
   {repositoryRoot:workspace,cwd:work,directory:capacity,store:observing,write:()=>{},cargoGraph:graph}),(error:unknown)=>error===held);
  const event=admissions.find(row=>(row.type==="submitted"||row.type==="queued")&&
   (row.request as {id?:string}|undefined)?.id!==blocking.id);
  assert.ok(event,JSON.stringify(admissions));
  const request=event.request as {key:string;estimate:{class:string;limitMegabytes:number}};
  assert.ok(validRequest(request),JSON.stringify(validRequest.errors));
  const narrow=expected==="after"&&entry.inspection;
  assert.equal(request.estimate.class,narrow?"tool-query:cargo-metadata":"phase:compile");
  if(narrow)assert.equal(request.estimate.limitMegabytes,fixture.inspectionMiB);
  else assert.ok(request.estimate.limitMegabytes>=fixture.compilePeakMiB,JSON.stringify(request));
  const state=await store.snapshot(),status=state.running.some((job:{key:string})=>job.key===request.key)?"running":"queued";
  assert.equal(status,narrow?"running":"queued");
  assert.equal(status,(admission.get(request.estimate.limitMegabytes,fixture.availableMiB) as {status:string}).status);
  if(narrow)exactKeys.push(request.key);
  console.log(JSON.stringify({name:entry.name,estimate:request.estimate,key:request.key,status}));
 }
 if(expected==="after"){
  assert.equal(exactKeys.length,3);
  assert.notEqual(exactKeys[0],exactKeys[1]);
  assert.equal(exactKeys[0]!.split("/")[0],exactKeys[1]!.split("/")[0]);
  assert.notEqual(exactKeys[0]!.split("/")[0],exactKeys[2]!.split("/")[0]);
  writeFileSync(manifest,manifestText);
  const controls:Record<string,unknown>[]=[];
  let changed=false,submissions=0;
  const store=createFileSchedulerStoreV1(join(temporary,"drift"),SCHEDULER_POLICY_V1,{
   host:()=>({budgetMegabytes:8192,availableMegabytes:8192}),
   onEvents:(events:Record<string,unknown>[])=>{controls.push(...events);},
  });
  const stopped=Error("Observed a replacement scheduler admission");
  const observing={...store,transact:async(...args:unknown[])=>{
   const value=await store.transact(...args);
   if(args[2]==="submit"){
    submissions++;
    if(submissions===1){writeFileSync(manifest,manifestText.replace("[workspace]",""));changed=true;}
    if(submissions===2)throw stopped;
   }
   return value;
  }};
  await assert.rejects(withBuildCapacityV1(["cargo",...fixture.cases[0]!.arguments],{...env},async()=>{throw Error("Unexpected body");},
   {repositoryRoot:workspace,cwd:work,directory:capacity,store:observing,write:()=>{},cargoGraph:graph}),(error:unknown)=>error===stopped);
  assert.equal(changed,true);
  const scheduled=controls.filter(row=>row.type==="submitted"||row.type==="queued")
   .map(row=>(row.request as {estimate:{class:string}}).estimate.class);
  assert.deepEqual(scheduled,["tool-query:cargo-metadata","phase:compile"]);
  console.log(JSON.stringify({name:"changed workspace while queued",scheduled,bodyRan:false}));

  writeFileSync(manifest,manifestText);
  const cancellation=new AbortController(),reason=Error("No longer waiting for the scheduled inspection");
  const cancelEvents:Record<string,unknown>[]=[];
  const cancelStore=createFileSchedulerStoreV1(join(temporary,"cancel"),SCHEDULER_POLICY_V1,{
   host:()=>({budgetMegabytes:fixture.compilePeakMiB+512,availableMegabytes:512+SCHEDULER_POLICY_V1.availableHeadroomMegabytes}),
   onEvents:(events:Record<string,unknown>[])=>{cancelEvents.push(...events);},
  });
  const held={id:"compile-held",key:"compile-held",agent:"compile-held",class:"compile",priority:"agent",depth:0,workspace:work,
   estimate:{class:"phase:compile",floorMegabytes:fixture.compilePeakMiB,limitMegabytes:fixture.compilePeakMiB}};
  await cancelStore.transact((state:unknown,at:number)=>{const decision=decideSubmitV1(SCHEDULER_POLICY_V1,state,held,at);return{events:decision.events,result:undefined};});
  const observingCancel={...cancelStore,transact:async(...args:unknown[])=>{
   const value=await cancelStore.transact(...args);
   if(args[2]==="submit")cancellation.abort(reason);
   return value;
  }};
  await assert.rejects(withBuildCapacityV1(["cargo",...fixture.cases[0]!.arguments],{...env},async()=>{throw Error("Cancelled body ran");},
   {repositoryRoot:workspace,cwd:work,directory:capacity,store:observingCancel,cargoGraph:graph,write:()=>{},
    control:{signal:cancellation.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined}}),
   (error:unknown)=>error===reason);
  assert.ok(cancelEvents.some(row=>row.type==="cancelled"));
  assert.equal((await cancelStore.snapshot()).queued.length,0);
  console.log(JSON.stringify({name:"cancelled outer waiter",retired:true,bodyRan:false}));
 }
}finally{oracle.close();rmSync(temporary,{recursive:true,force:true});}
