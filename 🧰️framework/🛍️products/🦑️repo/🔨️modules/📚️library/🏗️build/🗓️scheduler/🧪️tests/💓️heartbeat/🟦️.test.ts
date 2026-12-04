import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {lockSilenceMsV1} from "../../🚦️queue/🟦️.ts";
import {runScheduledV1} from "../../🎟️ticket/🟦️.ts";
import {physicalLockBackendV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";

test("heartbeat drains on fatal failure and a lost ticket",async()=>{
 using db=new Database(":memory:");const oracle=db.query("select ? = 'none' as ok");
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 expect(lockSilenceMsV1(SCHEDULER_POLICY_V1.heartbeatTimeoutMs)).toBeLessThan(SCHEDULER_POLICY_V1.heartbeatTimeoutMs-SCHEDULER_POLICY_V1.pollMs);
 for(const item of fixture.cases){const dir=mkdtempSync(join(base,"sched-"));try{
  const inner=createFileSchedulerStoreV1(dir,{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:10000})});let running=false,injected=false,drained=false;
  const store={...inner,async transact<T>(body:any,after?:any):Promise<T>{if(running&&!injected){injected=true;if(item.failure==="lost")return {status:"unknown"} as T;throw new Error("fatal");}return inner.transact<T>(body,after);}};
  const request={id:"one",agent:"a",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:"one",estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:20,limitMegabytes:20}};
  const attempt=runScheduledV1(store,request,async({signal})=>{running=true;await new Promise<void>(resolve=>{const timer=setTimeout(resolve,35);signal.addEventListener("abort",()=>{clearTimeout(timer);drained=true;resolve();},{once:true});});return{exit:"ok"};});
  if(item.recovered)expect((await attempt).exit).toBe("ok");else{await expect(attempt).rejects.toThrow(item.failure==="lost"?"lost":"fatal");expect(drained).toBe(true);}
  expect(Boolean((oracle.get(item.failure) as {ok:number}).ok)).toBe(item.recovered);expect(injected).toBe(true);
 }finally{rmSync(dir,{recursive:true,force:true});}}
});

test("a foreign lock holder is waited for without a timeout and without stealing the lock",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const dir=mkdtempSync(join(base,"sched-")),holder=physicalLockBackendV1();
 try{
  let waits=0;const store=createFileSchedulerStoreV1(dir,{...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:1000},{host:()=>({budgetMegabytes:10000}),onWait:()=>waits++,sleep:()=>new Promise(resolve=>setTimeout(resolve,2))});
  const request={id:"one",agent:"a",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:"one",estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:20,limitMegabytes:20}};
  const result=await runScheduledV1(store,request,async()=>{holder.retain(join(dir,"lock"));expect(holder.tryLock()).toBe(true);setTimeout(()=>holder.close(),35);await new Promise(resolve=>setTimeout(resolve,85));return{exit:"ok"};});
  expect(result.exit).toBe("ok");expect(waits).toBeGreaterThan(0);
 }finally{holder.close();rmSync(dir,{recursive:true,force:true});}
});

test("cancellation reaches and drains the running child",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const dir=mkdtempSync(join(base,"sched-")),abort=new AbortController();
 try{
  const store=createFileSchedulerStoreV1(dir,{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
  const request={id:"one",agent:"a",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:"one",estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:20,limitMegabytes:20}};
  let drained=false;const result=await runScheduledV1(store,request,async({signal})=>{setTimeout(()=>abort.abort(),5);await new Promise<void>(resolve=>signal.addEventListener("abort",()=>{drained=true;resolve();},{once:true}));return{exit:"cancelled"};},{signal:abort.signal});
  expect(drained).toBe(true);expect(result.exit).toBe("cancelled");
 }finally{rmSync(dir,{recursive:true,force:true});}
});
