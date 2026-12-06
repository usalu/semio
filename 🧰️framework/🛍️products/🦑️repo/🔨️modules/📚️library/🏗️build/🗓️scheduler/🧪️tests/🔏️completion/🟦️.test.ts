import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {applySchedulerEventV1,decideSubmitV1,decideTickV1,emptySchedulerStateV1,SCHEDULER_POLICY_V1,type SchedulerEventV1,type SchedulerStateV1} from "../../🟦️.ts";
import type {SchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {runScheduledV1} from "../../🎟️ticket/🟦️.ts";

test("completion retains custody of its running generation",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ? in ('expire','throw','replace') then 'lost' when ? = 'cancel' then 'cancelled' else 'ok' end as outcome");
 for(const item of fixture.cases){
  const policy={...SCHEDULER_POLICY_V1,heartbeatTimeoutMs:10,maxFinished:0},state=emptySchedulerStateV1();let at=0;
  const events:SchedulerEventV1[]=[],host={budgetMegabytes:10000};
  const record=(rows:readonly SchedulerEventV1[])=>{for(const event of rows){events.push(event);applySchedulerEventV1(policy,state,event);}};
  const store:SchedulerStoreV1={policy,now:()=>at,snapshot:async()=>{throw Error("unused");},async transact<T>(body:(state:SchedulerStateV1,at:number)=>{events:readonly SchedulerEventV1[];result:T}){record(decideTickV1(policy,state,at,host));const result=body(state,at);record(result.events);record(decideTickV1(policy,state,at,host));return result.result;}};
  const request={id:"one",agent:"a",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:"one",estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:20}};
  const abort=new AbortController();
  const attempt=runScheduledV1(store,request,async()=>{
   if(item.action==="cancel")abort.abort();
   if(["expire","throw","replace"].includes(item.action))at=10;
   if(item.action==="replace")await store.transact((current,time)=>{const decision=decideSubmitV1(policy,current,request,time);return{events:decision.events,result:undefined};});
   if(item.action==="throw")throw Error("work failed");
   return{exit:item.action==="cancel"?"cancelled":"ok"};
  },{signal:abort.signal,sleep:()=>new Promise(resolve=>setTimeout(resolve,1))});
  let outcome:string;try{outcome=(await attempt).exit;}catch(error){outcome=String(error).includes("lost")?"lost":"error";}
  expect(outcome).toBe(item.expected);expect((oracle.get(item.action,item.action) as {outcome:string}).outcome).toBe(item.expected);
  if(item.action==="replace"){expect(state.jobs.one?.status).toBe("running");expect(events.filter(event=>event.type==="completed")).toHaveLength(0);}
 }
});

test("completed work wakes a sleeping heartbeat before settling the ticket",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ? = 'resolve' then 'ok' else 'error' end as outcome");
 for(const row of fixture.sleepingHeartbeat){
  const policy={...SCHEDULER_POLICY_V1},state=emptySchedulerStateV1(),host={budgetMegabytes:10000};
  const apply=(events:readonly SchedulerEventV1[])=>events.forEach(event=>applySchedulerEventV1(policy,state,event));
  const store:SchedulerStoreV1={policy,now:()=>0,snapshot:async()=>{throw Error("unused");},async transact(body){
   apply(decideTickV1(policy,state,0,host));const result=body(state,0);apply(result.events);apply(decideTickV1(policy,state,0,host));return result.result;
  }};
  let woke=false;
  const sleep=(_ms:number,signal?:AbortSignal)=>new Promise<void>(resolve=>{
   const delayed=setTimeout(resolve,100);
   signal?.addEventListener("abort",()=>{clearTimeout(delayed);woke=true;resolve();},{once:true});
  });
  const request={id:"one",agent:"a",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:"one",estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:20}};
  const outcome=await runScheduledV1(store,request,async()=>{if(row.work==="reject")throw Error("error");return{exit:"ok"};},{sleep})
   .then(value=>value.exit,(error:Error)=>error.message);
  expect(outcome).toBe(row.expected);expect((oracle.get(row.work) as {outcome:string}).outcome).toBe(row.expected);expect(woke).toBe(true);
 }
});
