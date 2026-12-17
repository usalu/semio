import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {physicalLockBackendV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import * as api from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {admissionWaitedMillisecondsV1} from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {runScheduledV1} from "../../🎟️ticket/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const pause=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const request=(id:string)=>({id,agent:"a",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:id,estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:80,limitMegabytes:80}});
const oracle=()=>{const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout) as Record<string,"completes"|"expires">;};

async function scene<T>(run:(context:{store:ReturnType<typeof createFileSchedulerStoreV1>;root:string;control:()=>ReturnType<typeof api.createRequestedIssuedResourceControlV1>})=>Promise<T>):Promise<T>{
 const base=tmpdir();mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"sched-credit-"));
 try{
  return await api.withScriptProcessEnvelope(api.createScriptProcessEnvelope({version:1,owner:"fixture:queue-credit",maximumElapsedMilliseconds:0},{fixture:"queue-credit"},Date.now()),async original=>{
   const store=createFileSchedulerStoreV1(root,{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:100})});
   return run({store,root,control:()=>api.createRequestedIssuedResourceControlV1(api.createIssuedResourceControlV1(original,"fixture:queue-credit",0),fixture.budgetMilliseconds)});
  });
 }finally{rmSync(root,{recursive:true,force:true});}
}

const burn=async(control:{remainingMilliseconds:()=>number|null},milliseconds:number)=>{const until=performance.now()+milliseconds;while(performance.now()<until){control.remainingMilliseconds();await pause(10);}};

async function attempt(row:(typeof fixture.cases)[number]):Promise<"completes"|"expires">{
 return scene(async({store,root,control})=>{
  const loan=control();let release:()=>void=()=>{};
  const blocker=row.queue==="ticket"?runScheduledV1(store,request("blocker"),async()=>{await pause(row.queueMilliseconds);return{exit:"ok"};}):undefined;
  const holder=physicalLockBackendV1();
  if(row.queue==="lock"){writeFileSync(join(root,"lock"),"",{flag:"a"});holder.retain(join(root,"lock"));expect(holder.tryLock("exclusive")).toBe(true);release=()=>holder.close();setTimeout(release,row.queueMilliseconds);}
  if(blocker)await pause(40);
  try{
   const outcome=await runScheduledV1(store,request("subject"),async()=>{try{await burn(loan,row.executionMilliseconds);loan.remainingMilliseconds();return{exit:"ok"};}catch(error){if(error instanceof api.ResourceLoanDeadlineExhaustedV1)return{exit:"failed",reason:"expired"};throw error;}});
   await blocker;
   return outcome.exit==="ok"?"completes":"expires";
  }finally{release();}
 });
}

test("the neutral fixture is valid and the verdicts equal the independent Python oracle",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const expected=oracle();
 for(const row of fixture.cases)expect(await attempt(row),row.id).toBe(expected[row.id]!);
});

test("a long wait in the scheduler queue does not shorten the execution budget of a loan opened before it",async()=>{
 const row=fixture.cases[0]!;
 await scene(async({store,control})=>{
  const loan=control(),before=admissionWaitedMillisecondsV1();
  const blocker=runScheduledV1(store,request("blocker"),async()=>{await pause(row.queueMilliseconds);return{exit:"ok"};});await pause(40);
  let remainingAtStart=0;
  await runScheduledV1(store,request("subject"),async()=>{remainingAtStart=loan.remainingMilliseconds()!;return{exit:"ok"};});await blocker;
  expect(admissionWaitedMillisecondsV1()-before).toBeGreaterThan(row.queueMilliseconds-fixture.toleranceMilliseconds);
  expect(remainingAtStart).toBeGreaterThan(fixture.budgetMilliseconds-fixture.toleranceMilliseconds);
 });
});

test("cancelling a queued request stops its queue wait at once and no longer credits it",async()=>{
 await scene(async({store})=>{
  const blocker=runScheduledV1(store,request("blocker"),async()=>{await pause(900);return{exit:"ok"};});await pause(40);
  const abort=new AbortController(),started=performance.now();let ran=false;
  const queued=runScheduledV1(store,request("subject"),async()=>{ran=true;return{exit:"ok"};},{signal:abort.signal});
  setTimeout(()=>abort.abort(),60);
  expect((await queued).exit).toBe("cancelled");expect(ran).toBe(false);expect(performance.now()-started).toBeLessThan(500);
  const settled=admissionWaitedMillisecondsV1();await pause(100);
  expect(admissionWaitedMillisecondsV1()-settled).toBeLessThan(fixture.toleranceMilliseconds+100);
  await blocker;
 });
});
