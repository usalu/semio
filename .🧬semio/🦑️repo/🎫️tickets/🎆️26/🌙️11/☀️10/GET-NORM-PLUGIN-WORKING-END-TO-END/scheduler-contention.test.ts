import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {wardenProcessStartV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {SCHEDULER_POLICY_V1,schedulerTicketStateV1,type SchedulerEventV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts";
import schema from "./scheduler-contention.schema.json" with {type:"json"};
import fixture from "./scheduler-contention.fixture.json" with {type:"json"};

test("the actual writer handoff currently loses a live queued runner before its heartbeat",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);expect(fixture.waitMs).toBeGreaterThan(fixture.timeoutMs);expect(SCHEDULER_POLICY_V1.heartbeatTimeoutMs).toBe(fixture.timeoutMs);
 const base=join(import.meta.dirname,"🗑️generated");mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"sched-contend-"));
 let at=1000000,blocked=false,queueOperation="",queuePid=0;const events:SchedulerEventV1[]=[];
 const holder=preparePersistentPhysicalLockV1(join(directory,"lock"));
 const store=createFileSchedulerStoreV1(directory,SCHEDULER_POLICY_V1,{now:()=>at,host:()=>({budgetMegabytes:4096}),onEvents:rows=>events.push(...rows),onWait:()=>{if(blocked)return;blocked=true;const entries=readdirSync(join(directory,"queue"));expect(entries.length).toBe(1);const queued=JSON.parse(readFileSync(join(directory,"queue",entries[0]!),"utf8"));queueOperation=queued.operation;queuePid=queued.pid;at+=fixture.waitMs;holder.close();}});
 const start=wardenProcessStartV1(process.pid);expect(start).not.toBe("");
 const request={id:"ticket",agent:"fixture",workspace:"fixture",class:"compile" as const,priority:"agent" as const,depth:0,key:"held-source",estimate:{class:"compile",floorMegabytes:1,limitMegabytes:64},process:{pid:process.pid,start}};
 try{
  await store.transact((_state,time)=>({events:[{type:"submitted",at:time,jobId:request.id,request}],result:undefined}));
  let generation=0;await store.transact(state=>{generation=state.jobs.ticket!.seq;expect(state.jobs.ticket!.runner).toBe("ticket");return{events:[],result:undefined};});
  expect(holder.tryLock()).toBe(true);
  const observed=await store.transact((state,time)=>{const job=state.jobs[state.ticketJob.ticket!];if(job?.seq!==generation)return{events:[],result:{status:"unknown"}};return{events:[{type:"heartbeat",at:time,ticket:"ticket"}],result:schedulerTicketStateV1(SCHEDULER_POLICY_V1,state,"ticket",time)};},undefined,"heartbeat");
  expect(blocked).toBe(true);expect(queueOperation).toBe("heartbeat");expect(queuePid).toBe(process.pid);expect(observed.status).toBe("unknown");
  expect(events.filter(row=>row.type==="lost").map(row=>row.ticket)).toEqual(["ticket"]);
  expect(events.some(row=>row.type==="heartbeat"&&row.ticket==="ticket")).toBe(false);
 }finally{holder.close();rmSync(directory,{recursive:true,force:true});}
});

test("the desired queued-renewal invariant distinguishes live exact ownership from dead or wrong identities",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:"),oracle=db.query("SELECT ?1 AND ?2 AND ?3 AND ?4 AND ?5 AS renew");
 for(const row of fixture.cases){const expected=oracle.get(Number(row.alive),Number(row.startMatches),Number(row.ticketMatches),Number(row.generationMatches),Number(row.fresh)) as {renew:number};expect(Boolean(expected.renew)).toBe(row.renew);}
 db.close();
});

test("the actual transition still expires a runner whose original process is gone",async()=>{
 const deadPid=2147483647;expect(wardenProcessStartV1(deadPid)).toBe("");
 const base=join(import.meta.dirname,"🗑️generated");mkdirSync(base,{recursive:true});const directory=mkdtempSync(join(base,"sched-dead-"));let at=1000000;const events:SchedulerEventV1[]=[];
 const store=createFileSchedulerStoreV1(directory,SCHEDULER_POLICY_V1,{now:()=>at,host:()=>({budgetMegabytes:4096}),onEvents:rows=>events.push(...rows)});
 const request={id:"dead",agent:"fixture",workspace:"fixture",class:"compile" as const,priority:"agent" as const,depth:0,key:"dead-source",estimate:{class:"compile",floorMegabytes:1,limitMegabytes:64},process:{pid:deadPid,start:"former-process"}};
 try{
  await store.transact((_state,time)=>({events:[{type:"submitted",at:time,jobId:request.id,request}],result:undefined}));at+=fixture.waitMs;
  const observed=await store.transact((state,time)=>({events:[],result:schedulerTicketStateV1(SCHEDULER_POLICY_V1,state,"dead",time)}));
  expect(observed).toEqual({status:"finished",exit:"runner-lost"});expect(events.filter(row=>row.type==="lost").map(row=>row.ticket)).toEqual(["dead"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
