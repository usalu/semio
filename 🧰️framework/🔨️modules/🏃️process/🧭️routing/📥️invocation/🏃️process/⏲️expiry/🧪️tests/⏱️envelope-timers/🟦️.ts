import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{createRequire}from"node:module";
import{Database}from"bun:sqlite";
import schema from"../../../🧬️schema/🔣️.json";
import processBudgetSchema from"../../../../../../⏱️budget/🧬️schema/🔣️.json";
import cleanupSchema from"../../../🧬️schema/🧹️cleanup.json";
import policySchema from"../../../../🧬️schema/🔣️.json";
import corpus from"../⏱️timers/🧫️fixtures/🔣️.json";
import{beginAdmissionWaitV1}from"../../../🐕️watchdog/🟦️.ts";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withAcceptedPhysicalCleanupV1,readAcceptedPhysicalCleanupV1,beginAcceptedPhysicalCleanupV1}from"../../../🟦️.ts";



test("actual long finite Original and physical cleanup do not expire at timer overflow",async()=>{
 const maximumPolicyMilliseconds=policySchema.properties.maximumElapsedMilliseconds.maximum;
 for(const maximumElapsedMilliseconds of[maximumPolicyMilliseconds,maximumPolicyMilliseconds-1,3600000]){
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:long-process-timers",maximumElapsedMilliseconds},{fixture:"long-process-timers"},Date.now()),async invocation=>{
   const body=createIssuedResourceControlV1(invocation,"fixture:long-physical",0);
   await withAcceptedPhysicalCleanupV1(body,{version:1,kind:"artifact-scratch",resource:"fixture:long-physical",reserveMilliseconds:20},async(token,control)=>{
    const facts=readAcceptedPhysicalCleanupV1(token);await new Promise<void>(done=>setTimeout(done,40));expect(invocation.control.signal.aborted).toBe(false);expect(control.signal.aborted).toBe(false);expect(facts.cleanupSignal.aborted).toBe(false);await beginAcceptedPhysicalCleanupV1(token);await new Promise<void>(done=>setTimeout(done,5));expect(facts.cleanupSignal.aborted).toBe(false);
   });
  });
 }
 for(const maximumElapsedMilliseconds of[maximumPolicyMilliseconds+1,2147483647,2147483648,9007199254740991])expect(()=>createScriptProcessEnvelope({version:1,owner:"fixture:unrepresentable-timer",maximumElapsedMilliseconds},{},Date.now())).toThrow();
},5000);

test("actual body drain retires its control timer before terminal cleanup",async()=>{
 const realTimeout=globalThis.setTimeout,realClear=globalThis.clearTimeout,scheduled:{handle:ReturnType<typeof setTimeout>;callback:()=>void}[]=[],cleared=new Set<ReturnType<typeof setTimeout>>(),require=createRequire(import.meta.url),database=new Database(":memory:");
 expect(new(require("ajv").default)({strict:true}).validate(schema.definitions.PhysicalBodyTimerRetirement,corpus.bodyRetirement)).toBe(true);
 try{
  globalThis.setTimeout=((callback:()=>void,milliseconds:number)=>{const handle=realTimeout(callback,milliseconds);scheduled.push({handle,callback});return handle;})as typeof setTimeout;
  globalThis.clearTimeout=((handle:ReturnType<typeof setTimeout>)=>{cleared.add(handle);realClear(handle);})as typeof clearTimeout;
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:retired-body-timer",maximumElapsedMilliseconds:policySchema.properties.maximumElapsedMilliseconds.maximum},{},Date.now()),invocation=>withAcceptedPhysicalCleanupV1(createIssuedResourceControlV1(invocation,"fixture:retired-body",0),{version:1,kind:"artifact-scratch",resource:"fixture:retired-body",reserveMilliseconds:20},async(token,body)=>{
   const count=scheduled.length;await beginAcceptedPhysicalCleanupV1(token);const retired=scheduled.filter(row=>cleared.has(row.handle));for(const row of retired)row.callback();
   const actual={scheduled:count,bodyRetired:retired.length,wholeRetained:count-retired.length,staleCallbackAborts:body.signal.aborted||invocation.control.signal.aborted||readAcceptedPhysicalCleanupV1(token).cleanupSignal.aborted,staleCallbackRearms:scheduled.length!==count};expect(actual).toEqual(corpus.bodyRetirement);
   const oracle=database.query("SELECT json_array_length(?1) scheduled,(SELECT count(*) FROM json_each(?1) WHERE json_extract(value,'$.retired')=1) retired").get(JSON.stringify(scheduled.map(row=>({retired:cleared.has(row.handle)}))))as{scheduled:number;retired:number};expect(oracle.scheduled).toBe(actual.scheduled);expect(oracle.retired).toBe(actual.bodyRetired);
  }));
  expect(scheduled.every(row=>cleared.has(row.handle))).toBe(true);
 }finally{globalThis.setTimeout=realTimeout;globalThis.clearTimeout=realClear;for(const row of scheduled)realClear(row.handle);database.close();}
},5000);

test("physical body and whole cleanup deadlines are credited for the time the process waits for machine admission",async()=>{
 const seen:{during?:boolean;after?:boolean}={};
 await expect(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:credited-body-timer",maximumElapsedMilliseconds:300},{},Date.now()),invocation=>withAcceptedPhysicalCleanupV1(createIssuedResourceControlV1(invocation,"fixture:credited-body",0),{version:1,kind:"artifact-scratch",resource:"fixture:credited-body",reserveMilliseconds:20},async(token,body)=>{
  const facts=readAcceptedPhysicalCleanupV1(token),leave=beginAdmissionWaitV1();
  await new Promise<void>(done=>setTimeout(done,500));
  seen.during=body.signal.aborted||facts.cleanupSignal.aborted;
  leave();
  await new Promise<void>(done=>setTimeout(done,350));
  seen.after=body.signal.aborted;
}))).rejects.toThrow("Original physical cleanup deadline exhausted");
 expect(seen).toEqual({during:false,after:true});
},5000);
