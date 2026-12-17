import {expect} from "bun:test";
import {Database} from "bun:sqlite";
import {defineTestAdapter} from "@semio-tech/framework/test/adapter";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostSampleV1} from "../../🟦️.ts";
import {currentSample} from "../../🎫️gate/📖️status/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1(decisionFixture.policy),host=fixture.host as HostSampleV1,control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>Promise.resolve()};

async function lastGoodSample(){
 using database=new Database(":memory:");
 const oracle=database.query<{state:string},[number,number,number]>("SELECT CASE WHEN ?1 BETWEEN 0 AND ?2 THEN 'cached' WHEN ?3 THEN 'held' ELSE 'fresh' END AS state");
 const results=new Map<string,HostSampleV1>();
 for(const item of fixture.fallback){
  const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"hc-stale-"));
  try{
   expect(oracle.get(item.ageMs,policy.wait.sampleMaximumAgeMilliseconds,Number(item.fails))?.state,item.name).toBe(item.expect);
   writeFileSync(join(directory,"sample.json"),JSON.stringify({host,swappedOutMegabytes:0,declared:""}));
   const now=host.atMs+item.ageMs,newer={...host,atMs:now},sample=async()=>{if(item.fails)throw Error("starved");return{host:newer,swappedOutMegabytes:0};};
   const result=await currentSample(directory,policy,control,{now:()=>now,sample},{});
   if(item.expect==="cached")expect(result,item.name).toEqual(host);
   else if(item.expect==="held")expect(result,item.name).toEqual({...host,pressure:"critical",counters:"partial"});
   else expect(result,item.name).toEqual(newer);
   results.set(item.name,result);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
 return results;
}

async function noMadeUpHost(){
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"hc-stale-"));
 try{await expect(currentSample(directory,policy,control,{now:()=>host.atMs,sample:async()=>{throw Error("starved");}},{})).rejects.toThrow("starved");}
 finally{rmSync(directory,{recursive:true,force:true});}
}

async function staleAdmission(){
 const at=host.atMs+policy.load.overrideAfterMilliseconds+1000,waiters=[{request:fixture.request,arrivedAtMs:host.atMs,pid:1},{request:fixture.second,arrivedAtMs:host.atMs+1,pid:2}] as never;
 const results=await lastGoodSample(),held=results.get(fixture.admission.heldCase)!;
 const fresh=evaluateHostCapacityV1(policy,{...host,atMs:at},[],waiters,at),stale=evaluateHostCapacityV1(policy,held,[],waiters,at);
 expect(fresh.decisions.filter(row=>row.verdict==="admit").length).toBe(fixture.admission.freshAdmitted);
 const admitted=stale.decisions.filter(row=>row.verdict==="admit");
 expect(admitted.length).toBe(fixture.admission.staleAdmitted);
 expect(stale.decisions.map(row=>row.reason)).toEqual([fixture.admission.staleReason,fixture.admission.staleReason] as never);
}

const run=(body:()=>unknown)=>async()=>{try{await body();}catch(error){throw Object.assign(new Error(String((error as Error)?.stack??error)),{name:"AssertionError"});}return{projection:true};};

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "failed-refresh-holds-admission":{subject:run(async()=>{await lastGoodSample();await noMadeUpHost();})},
 "missing-pressure-evidence-prevents-override":{subject:run(staleAdmission)},
}});
