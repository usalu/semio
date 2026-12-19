/** 🚦️ Admission retains its queue position through transient roster contention. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {testScratchRootV1} from "../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import {join} from "node:path";
import {ConcurrentEditErrorV1,concurrentEditV1} from "../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import decisionFixture from "../🧫️fixtures/🔣️.json" with {type:"json"};

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const host=()=>({version:1 as const,atMs:Date.now(),platform:"darwin" as const,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const control=(signal:AbortSignal)=>({signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=()=>({id:newHostCapacityIdV1(),operation:"command" as const,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:128,perJobMegabytes:0,cpuPerJob:1});

test("busy roster retries retain the original waiter and release the lock",async()=>{
 const oracle=new Database(":memory:"),expected=oracle.query("select ?1 as admitted, case when ?1 then 2 else 1 end as reads");
 try{for(const row of fixture.cases){
  const directory=mkdtempSync(join(testScratchRootV1("host-roster-retry"),"gate-churn-")),controller=new AbortController(),seen:{name:string;arrival:number}[]=[];
  try{
   let calls=0;
   const options={directory,policy,request:request(),control:control(controller.signal),environment:{LANG:"en_US.UTF-8"},write:()=>{},sample:async()=>({host:host(),swappedOutMegabytes:0}),beforeAdmissionRosterRead:()=>{
    const name=readdirSync(join(directory,"queue"))[0]!,record=JSON.parse(readFileSync(join(directory,"queue",name),"utf8"));seen.push({name,arrival:record.arrivedAtMs});
    if(++calls===1){const path=join(directory,row.directory);throw "exhausted" in row&&row.exhausted?new ConcurrentEditErrorV1("busy",path,undefined,1,{attempts:6,message:"exhausted",cause:Error("busy")}):concurrentEditV1("busy",path);}
   }};
   let admitted=false,failed=false;
   try{await withHostCapacityV1(options,async()=>{admitted=true;});}catch{failed=true;}
   const wanted=expected.get(Number(row.retry)) as {admitted:number;reads:number};
   expect(admitted,row.name).toBe(Boolean(wanted.admitted));expect(failed,row.name).toBe(!row.retry);expect(seen.length,row.name).toBe(wanted.reads);
   if(row.retry)expect(seen[1],row.name).toEqual(seen[0]);
   expect(readdirSync(join(directory,"queue")),row.name).toEqual([]);
   expect(readdirSync(directory).some(name=>name==="lock"),row.name).toBe(false);
  }finally{controller.abort();rmSync(directory,{recursive:true,force:true});}
 }}finally{oracle.close();}
},15000);

test("cancellation while retrying roster contention removes the waiter and preserves its reason",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("host-roster-retry"),"gate-cancel-")),controller=new AbortController(),reason=Error("cancel admission");let calls=0;
 try{
  const options={directory,policy,request:request(),control:control(controller.signal),environment:{LANG:"en_US.UTF-8"},write:()=>{},sample:async()=>({host:host(),swappedOutMegabytes:0}),beforeAdmissionRosterRead:()=>{calls++;controller.abort(reason);throw concurrentEditV1("busy",join(directory,"grants"));}};
  await expect(withHostCapacityV1(options,async()=>{})).rejects.toBe(reason);
  expect(calls).toBe(1);expect(readdirSync(join(directory,"queue"))).toEqual([]);expect(readdirSync(directory).some(name=>name==="lock")).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});