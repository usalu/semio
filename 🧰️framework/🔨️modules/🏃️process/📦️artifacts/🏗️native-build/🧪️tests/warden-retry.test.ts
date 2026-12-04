import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./warden-retry.json" with {type:"json"};
import {cargoCleanupSupersedesV1,cargoWardenCancelsV1,cargoPlanningWardenCancelsV1,retryCargoArtifactAttemptV1} from "../🧯️warden-retry/🟦️.ts";
import {HostWardenCancelledErrorV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {join} from "node:path";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withIssuedResourceOperationV1} from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import planningCases from "./warden-planning.json" with {type:"json"};
import planningSchema from "./warden-planning.schema.json" with {type:"json"};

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
