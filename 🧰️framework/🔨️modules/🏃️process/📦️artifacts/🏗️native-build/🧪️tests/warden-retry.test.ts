import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./warden-retry.json" with {type:"json"};
import {componentStageReplayV1,componentStageWardenCancelV1,stageKilledBySignalV1,cargoCleanupSupersedesV1,cargoWardenCancelsV1,cargoPlanningWardenCancelsV1,componentPassWardenCancelV1,componentPassReplayStagesV1,retryCargoArtifactAttemptV1,retryComponentPassWardenV1,runContainedComponentPassV1} from "../🧯️warden-retry/🟦️.ts";
import {HostWardenCancelledErrorV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {join} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withIssuedResourceOperationV1} from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import planningCases from "./warden-planning.json" with {type:"json"};
import planningSchema from "./warden-planning.schema.json" with {type:"json"};
import componentCases from "./warden-component.json" with {type:"json"};

test("component restart binds a single unpublished warm attempt to its exact signalled child",()=>{
 const oracle=new Ajv().compile({type:"object",required:["pid","started","ended","signal","aborted","eligible","recordPid","recordAt"],properties:{pid:{const:42},started:{const:10},ended:{const:20},signal:{enum:["SIGTERM","SIGKILL"]},aborted:{const:false},eligible:{const:true},recordPid:{const:42},recordAt:{type:"integer",minimum:10,maximum:20}}});
 for(const row of componentCases){const record={pid:row.recordPid,start:"exact",atMs:row.recordAt};expect(oracle(row)).toBe(row.retry);expect(componentPassWardenCancelV1({pid:row.pid,start:"exact"},row.started,row.ended,row.signal,row.aborted,row.eligible,record)).toBe(row.retry);expect(componentPassWardenCancelV1({pid:row.pid,start:"different"},row.started,row.ended,row.signal,row.aborted,row.eligible,record)).toBe(false);}
});

test("successful provenance and reclaim bookkeeping permit recovery, publication and failed cleanup do not",()=>{
 const records=[{component:"prototype-00-lean",stage:"provenance",ok:true},{component:"prototype-00-lean",stage:"reclaim",ok:true}];
 expect(componentPassReplayStagesV1("prototype-00-lean",records)).toBe(true);
 expect(componentPassReplayStagesV1("prototype-00-lean",[...records,{component:"prototype-00-lean",stage:"browser",ok:true}])).toBe(false);
 expect(componentPassReplayStagesV1("prototype-00-lean",[records[0]!,{...records[1]!,ok:false}])).toBe(false);
 expect(componentPassReplayStagesV1("prototype-00-lean",[{...records[0]!,component:"other"}])).toBe(false);
});

test("component restart re-enters only after an authenticated, fully unwound failure",async()=>{
 const cancel={version:1 as const,pid:42,start:"exact",kind:"cargo",owner:"test",command:"cargo",megabytes:1,atMs:10,reason:"danger" as const,ancestors:[]};
 const original=Error("Cargo exited 143"),events:string[]=[],options={directory:join(import.meta.dir,"absent-warden-test"),report:()=>{}};
 let attempts=0;
 expect(await retryComponentPassWardenV1(async()=>{events.push("enter");if(++attempts===1){const error=new HostWardenCancelledErrorV1([cancel]);Object.defineProperty(error,"cause",{value:original});events.push("unwound");throw error;}events.push("complete");return 2;},options)).toBe(2);
 expect(events).toEqual(["enter","unwound","enter","complete"]);
 for(const failure of [original,new AggregateError([new HostWardenCancelledErrorV1([cancel]),Error("cleanup")],"cleanup")]){let runs=0;await expect(retryComponentPassWardenV1(async()=>{runs++;throw failure;},options)).rejects.toBe(failure);expect(runs).toBe(1);}
 let runs=0;const capped=new HostWardenCancelledErrorV1([{...cancel,reason:"cap"}]);Object.defineProperty(capped,"cause",{value:original});await expect(retryComponentPassWardenV1(async()=>{runs++;throw capped;},options)).rejects.toBe(capped);expect(runs).toBe(1);expect(capped.cause).toBe(original);
});

test("component replay contains a tracked driver failure before reacquiring inputs",async()=>{
 const cancel={version:1 as const,pid:42,start:"exact",kind:"cargo",owner:"test",command:"cargo",megabytes:1,atMs:10,reason:"danger" as const,ancestors:[]};
 const events:string[]=[],envelope=createScriptProcessEnvelope({version:1,owner:"test:contained-component-retry",maximumElapsedMilliseconds:0},{},Date.now());let attempt=0;
 await withScriptProcessEnvelope(envelope,async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"law:component-retry",0);
  const value=await retryComponentPassWardenV1(()=>runContainedComponentPassV1(control,child=>withIssuedResourceOperationV1(child,async()=>{events.push(`inputs:${++attempt}`);if(attempt===1){try{throw new HostWardenCancelledErrorV1([cancel]);}finally{events.push("cleanup");}}return 2;})),{directory:join(import.meta.dir,"absent-warden-test"),report:()=>{}});
  expect(value).toBe(2);await withIssuedResourceOperationV1(control,async()=>{events.push("parent-open");});
 });
 expect(events).toEqual(["inputs:1","cleanup","inputs:2","parent-open"]);
});

test("an uncontained tracked cancellation closes the Original despite a retry wrapper",async()=>{
 const cancel={version:1 as const,pid:42,start:"exact",kind:"cargo",owner:"test",command:"cargo",megabytes:1,atMs:10,reason:"danger" as const,ancestors:[]};
 const error=new HostWardenCancelledErrorV1([cancel]),envelope=createScriptProcessEnvelope({version:1,owner:"test:uncontained-component-retry",maximumElapsedMilliseconds:0},{},Date.now());let entered=0;
 await expect(withScriptProcessEnvelope(envelope,async invocation=>{const control=createIssuedResourceControlV1(invocation,"law:uncontained-retry",0);return retryComponentPassWardenV1(()=>withIssuedResourceOperationV1(control,async()=>{entered++;throw error;}),{directory:join(import.meta.dir,"absent-warden-test"),report:()=>{}});})).rejects.toBe(error);
 expect(entered).toBe(1);
});

test("contained component attempts preserve terminal failures and original cancellation",async()=>{
 const cancel={version:1 as const,pid:42,start:"exact",kind:"cargo",owner:"test",command:"cargo",megabytes:1,atMs:10,reason:"danger" as const,ancestors:[]};
 const ordinary=Error("compiler failed"),cleanup=new AggregateError([new HostWardenCancelledErrorV1([cancel]),Error("cleanup failed")],"cleanup"),cap=new HostWardenCancelledErrorV1([{...cancel,reason:"cap"}]);
 for(const failure of [ordinary,cleanup,cap]){let runs=0;const envelope=createScriptProcessEnvelope({version:1,owner:"test:terminal-component-retry",maximumElapsedMilliseconds:0},{},Date.now());await expect(withScriptProcessEnvelope(envelope,async invocation=>{const control=createIssuedResourceControlV1(invocation,"law:terminal-retry",0);return retryComponentPassWardenV1(()=>runContainedComponentPassV1(control,child=>withIssuedResourceOperationV1(child,async()=>{runs++;throw failure;})),{directory:join(import.meta.dir,"absent-warden-test"),report:()=>{}});})).rejects.toBe(failure);expect(runs).toBe(1);}
 const abort=new AbortController(),reason=Error("caller cancelled"),envelope=createScriptProcessEnvelope({version:1,owner:"test:cancel-component-retry",maximumElapsedMilliseconds:0},{},Date.now());let runs=0;
 await expect(withScriptProcessEnvelope(envelope,async invocation=>{const control=createIssuedResourceControlV1(invocation,"law:cancel-retry",0,abort.signal);return retryComponentPassWardenV1(()=>runContainedComponentPassV1(control,child=>withIssuedResourceOperationV1(child,async()=>{runs++;abort.abort(reason);throw reason;})),{directory:join(import.meta.dir,"absent-warden-test"),signal:abort.signal,report:()=>{}});})).rejects.toBe(reason);expect(runs).toBe(1);
});

test("each inner recovery receives a freshly contained driver and fresh input control",async()=>{
 const envelope=createScriptProcessEnvelope({version:1,owner:"test:inner-component-retry",maximumElapsedMilliseconds:0},{},Date.now()),events:string[]=[];let attempt=0;
 await withScriptProcessEnvelope(envelope,async invocation=>{const control=createIssuedResourceControlV1(invocation,"law:inner-retry",0),run=()=>runContainedComponentPassV1(control,child=>withIssuedResourceOperationV1(child,async()=>{events.push(`inputs:${++attempt}`);if(attempt===1)throw Error("disk full");return 2;}));let value:number;try{value=await run();}catch(error){expect((error as Error).message).toBe("disk full");value=await run();}expect(value).toBe(2);await withIssuedResourceOperationV1(control,async()=>{events.push("parent-open");});});
 expect(events).toEqual(["inputs:1","inputs:2","parent-open"]);
});

test("planning retries require the exact live child and its own Warden cancellation",()=>{
 expect(new Ajv().validate(planningSchema,planningCases)).toBe(true);
 const oracle=new Ajv().compile({type:"object",properties:{signal:{const:"SIGTERM"},aborted:{const:false},pid:{const:42},start:{const:"exact"},atMs:{type:"integer",minimum:10}}});
 for(const row of planningCases){const record={pid:row.pid,start:row.start,atMs:row.atMs};expect(oracle(row)).toBe(row.retry);expect(cargoPlanningWardenCancelsV1({pid:42,start:"exact"},10,row.signal,row.aborted,[record])).toEqual(row.retry?[record]:[]);}
});

test("Cargo retries only its own failed, live warden-cancelled attempt",()=>{
 const valid=new Ajv().compile({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:1,items:{type:"object",required:["status","aborted","record","retry"],properties:{status:{type:"integer"},aborted:{type:"boolean"},record:{enum:["self","descendant","old","other"]},retry:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false});
 expect(valid(cases)).toBe(true);
 for(const row of cases.cases){const record={pid:row.record==="self"?42:99,ancestors:row.record==="descendant"?[42]:[7],atMs:row.record==="old"?9:10};expect(cargoWardenCancelsV1(42,10,row.status,row.aborted,[record])).toEqual(row.retry?[record]:[]);}
});

test("a warden retry rechecks the held plan and publishes only the new capture",async()=>{
 const cancel={version:1 as const,pid:42,start:"1",kind:"cargo",owner:"test",command:"cargo",megabytes:5550,atMs:10,reason:"danger" as const,ancestors:[7]};
 const events:string[]=[],options={directory:join(import.meta.dir,"absent-warden-test"),report:()=>{}};
 let attempts=0;
 const envelope=createScriptProcessEnvelope({version:1,owner:"test:cargo-artifact-retry",maximumElapsedMilliseconds:0},{},Date.now());
 const result=await withScriptProcessEnvelope(envelope,async invocation=>{const control=createIssuedResourceControlV1(invocation,"law:warden-retry",0);return withIssuedResourceOperationV1(control,()=>retryCargoArtifactAttemptV1(async()=>{events.push("recheck")},()=>withIssuedResourceOperationV1(control,async()=>{const capture=++attempts;events.push("capture:"+capture);if(capture===1)return new HostWardenCancelledErrorV1([cancel]);events.push("publish:"+capture);return capture}),options));});
 expect(result).toBe(2);expect(events).toEqual(["recheck","capture:1","recheck","capture:2","publish:2"]);
 let rechecks=0,completed=0;await retryCargoArtifactAttemptV1(async()=>{if(++rechecks===2)throw new HostWardenCancelledErrorV1([cancel]);},async()=>{if(++completed===1)throw new HostWardenCancelledErrorV1([cancel]);return completed;},options);expect(rechecks).toBe(3);expect(completed).toBe(2);
 let ordinary=0;await expect(retryCargoArtifactAttemptV1(async()=>{},async()=>{ordinary++;throw Error("compiler")},options)).rejects.toThrow("compiler");expect(ordinary).toBe(1);
 let capped=0;await expect(retryCargoArtifactAttemptV1(async()=>{},async()=>{capped++;throw new HostWardenCancelledErrorV1([{...cancel,reason:"cap"}])},options)).rejects.toBeInstanceOf(HostWardenCancelledErrorV1);expect(capped).toBe(1);
 let checks=0,captures=0;await expect(retryCargoArtifactAttemptV1(async()=>{if(++checks===2)throw Error("source changed")},async()=>{captures++;throw new HostWardenCancelledErrorV1([cancel])},options)).rejects.toThrow("source changed");expect(captures).toBe(1);
 const controller=new AbortController();let cancelledAttempts=0;await expect(retryCargoArtifactAttemptV1(async()=>{},async()=>{cancelledAttempts++;controller.abort(Error("cancelled"));throw new HostWardenCancelledErrorV1([cancel])},{...options,signal:controller.signal})).rejects.toThrow("cancelled");expect(cancelledAttempts).toBe(1);
 expect(cargoCleanupSupersedesV1(true,new HostWardenCancelledErrorV1([cancel]))).toBe(true);expect(cargoCleanupSupersedesV1(true,Error("compiler"))).toBe(false);expect(cargoCleanupSupersedesV1(false,undefined)).toBe(true);
 let cleanupAttempts=0;await expect(retryCargoArtifactAttemptV1(async()=>{},async()=>{cleanupAttempts++;let failure:unknown=new HostWardenCancelledErrorV1([cancel]);const cleanup=Error("capture cleanup failed");if(cargoCleanupSupersedesV1(true,failure))failure=cleanup;throw failure;},options)).rejects.toThrow("capture cleanup failed");expect(cleanupAttempts).toBe(1);
});

test("a post-link stage killed by the warden is requeued with its stage failure retained, any other stage failure is not",async()=>{
 const cancel={version:1 as const,pid:88248,start:"exact",kind:"wasm-tool",owner:"test",command:"wasm-opt core.wasm",megabytes:4123,atMs:1000,reason:"danger" as const,ancestors:[150,139],grantMegabytes:3072};
 const killed=new Error("wasm-opt failed for core.wasm",{cause:new Error("wasm-opt core.wasm exited with status null signal SIGKILL [sent from outside this process]")});
 expect(stageKilledBySignalV1(killed)).toBe(true);expect(stageKilledBySignalV1(new Error("wasm-opt exited with status 1 signal null"))).toBe(false);
 const typed=componentStageWardenCancelV1(killed,150,500,false,[cancel])!;
 expect(typed).toBeInstanceOf(HostWardenCancelledErrorV1);expect(typed.cause).toBe(killed);expect(typed.cancels).toEqual([cancel]);
 expect(componentStageWardenCancelV1(killed,150,500,true,[cancel])).toBeUndefined();
 expect(componentStageWardenCancelV1(killed,151,500,false,[cancel])).toBeUndefined();
 expect(componentStageWardenCancelV1(killed,150,2000,false,[cancel])).toBeUndefined();
 expect(componentStageWardenCancelV1(new Error("wasm-opt exited with status 1 signal null"),150,500,false,[cancel])).toBeUndefined();
 expect(componentStageWardenCancelV1(typed,150,500,false,[cancel])).toBeUndefined();
 expect(componentStageReplayV1([{stage:"optimize",ok:false},{stage:"transpile",ok:true},{stage:"model",ok:true}])).toBe(true);
 expect(componentStageReplayV1([{stage:"optimize",ok:false},{stage:"browser",ok:true}])).toBe(false);
 expect(componentStageReplayV1([{stage:"browser",ok:false}])).toBe(true);
 let attempts=0;const lines:string[]=[];
 expect(await retryComponentPassWardenV1(async()=>{if(++attempts===1)throw typed;return attempts;},{directory:join(import.meta.dir,"absent-warden-test"),report:line=>lines.push(line)})).toBe(2);
 expect(lines.length).toBeGreaterThan(0);
});
