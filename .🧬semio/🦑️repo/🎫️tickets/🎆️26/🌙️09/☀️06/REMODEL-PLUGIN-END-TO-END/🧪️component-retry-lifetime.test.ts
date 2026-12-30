import { test, expect } from "bun:test";
import { resolve } from "node:path";
import { AsyncLocalStorage } from "node:async_hooks";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🧫️component-attempts.json" with {type:"json"};
import schema from "./🧫️component-attempts.schema.json" with {type:"json"};

const root=process.cwd();
const api=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const {withRetainedOperationsV1,withRetainedOperationV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🪢️lifetime/🟦️.ts"));
const {retryRetainedArtifactV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts"));
const {AdmissionTempfailErrorV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts"));
const {captureComponentProductLeaseTaskV1}=await import(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🔒️lease-task/🟦️.ts"));
const {withLeaseTaskV1,currentLeaseLineageV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts"));

test("contained compiler retry preserves its successful receipt and later real failures",async()=>{
 for(const laterFailure of [false,true]){
  const first=new AdmissionTempfailErrorV1("first temporary admission"),later=Error("real stage failure");
  let attempts=0;const receipt={stage:"linked",digest:"same-stage"};
  const envelope=api.createScriptProcessEnvelope({version:1,owner:"fixture:archive-retry",maximumElapsedMilliseconds:0},{},Date.now());
  const result=await api.withScriptProcessEnvelope(envelope,async invocation=>{
   const control=api.createIssuedResourceControlV1(invocation,"fixture:compiler",0);
   return withRetainedOperationsV1(control,100,async(lifetime,held)=>withRetainedOperationV1(lifetime,held,async outer=>{
    const actual=await retryRetainedArtifactV1(outer,child=>withRetainedOperationV1(lifetime,child,async()=>{
     if(++attempts===1)throw first;
     if(laterFailure)throw later;
     return receipt;
    }),{wait:async()=>{},report:()=>{},progress:()=>0});
    return actual;
   }));
  }).catch(error=>error);
  expect(result).toBe(laterFailure?later:receipt);
  expect(attempts).toBe(2);
 }
});

test("pre-captured product lease lineage preserves the active retry owner",async()=>{
 const envelope=api.createScriptProcessEnvelope({version:1,owner:"fixture:captured-lease-retry",maximumElapsedMilliseconds:0},{},Date.now());
 await api.withScriptProcessEnvelope(envelope,async invocation=>{
  const control=api.createIssuedResourceControlV1(invocation,"fixture:compiler",0);
  await withLeaseTaskV1(async()=>{
   const original=currentLeaseLineageV1(),other=new AsyncLocalStorage<string>();
   const result=await other.run("compiler-store",async()=>{const product=captureComponentProductLeaseTaskV1();return api.withContainedIssuedResourceControlV1(control,async()=>{
    const active=api.containedResourceAttemptV1();expect(active).toBeDefined();
    return other.run("writer",()=>product(async()=>({same:api.containedResourceAttemptV1()===active,receipt:other.getStore(),lineage:currentLeaseLineageV1()?.slice(1)})));
   });});
   expect(result).toEqual({status:"completed",value:{same:true,receipt:"compiler-store",lineage:original}});
  });
 });
});

test("pre-captured product task contains each real attempt and keeps the selected receipt",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 using db=new Database(":memory:");
 for(const row of cases){
  const expected=db.query("select count(*) as count, max(case when value <> 'tempfail' then value end) as result from json_each(?1)").get(JSON.stringify(row.attempts)) as {count:number,result:string};
  expect(expected).toEqual({count:row.count,result:row.result});
  const first=new AdmissionTempfailErrorV1("first temporary admission"),fatal=Error("real stage failure"),receipt={stage:"linked",digest:row.name};let attempts=0;
  const envelope=api.createScriptProcessEnvelope({version:1,owner:"fixture:captured-"+row.name,maximumElapsedMilliseconds:0},{},Date.now());
  const result=await api.withScriptProcessEnvelope(envelope,async invocation=>{
   const control=api.createIssuedResourceControlV1(invocation,"fixture:compiler",0);
   return withRetainedOperationsV1(control,100,async(lifetime,held)=>withRetainedOperationV1(lifetime,held,async outer=>{
    const product=captureComponentProductLeaseTaskV1();
    return retryRetainedArtifactV1(outer,child=>product(()=>withRetainedOperationV1(lifetime,child,async()=>{
     const action=row.attempts[attempts++];if(action==="tempfail")throw first;if(action==="fatal")throw fatal;return receipt;
    })),{wait:async()=>{},report:()=>{},progress:()=>0});
   }));
  }).catch(error=>error);
  expect(attempts).toBe(row.count);expect(result).toBe(row.result==="success"?receipt:fatal);
 }
});
