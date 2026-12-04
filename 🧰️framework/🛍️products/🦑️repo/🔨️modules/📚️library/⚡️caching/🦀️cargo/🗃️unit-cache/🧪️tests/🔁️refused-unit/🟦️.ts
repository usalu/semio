import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import budgetVectors from "./retry-budget.json" with {type:"json"};
import{offloadUnitModeAllowsV1}from"../../../../../🏗️build/🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts";
import{PARENT_MEMORY_EXIT_V1,settleRefusedUnitV1}from"../../🔁️refused-unit/🟦️.ts";

/** 🔁️ Contract: a unit of 2291 MB under a grant of 2282 MB is refused, not run and not failed: it goes to the fleet when a machine takes it, else it is queued again until the grant has grown. */
const ports=(overrides:Partial<Parameters<typeof settleRefusedUnitV1<{status:number}>>[0]>={})=>({first:{status:PARENT_MEMORY_EXIT_V1},attempt:async()=>({status:0}),offload:async()=>undefined,release:()=>undefined,wait:async()=>undefined,pauseMilliseconds:1,cancelled:()=>undefined,report:()=>undefined,...overrides});

test("a refused unit that no machine of the fleet takes is queued again until its grant has grown, then compiles",async()=>{
 let grant=2282,attempts=0,released=0,waits=0;const need=2291;
 const outcome=await settleRefusedUnitV1(ports({attempt:async()=>{attempts++;if(attempts===3)grant=2400;return{status:grant>=need?0:PARENT_MEMORY_EXIT_V1};},release:()=>{released++;},wait:async()=>{waits++;}}));
 expect(outcome.status).toBe(0);expect(attempts).toBe(3);expect(waits).toBe(3);expect(released).toBeGreaterThan(0);
});

test("a refused unit is offloaded when a fleet machine takes it, without another local attempt",async()=>{
 let attempts=0;
 const outcome=await settleRefusedUnitV1(ports({offload:async()=>({status:0}),attempt:async()=>{attempts++;return{status:1};}}));
 expect(outcome.status).toBe(0);expect(attempts).toBe(0);
});

test("cancellation preserves the signal and non-refusal statuses remain final",async()=>{
 expect((await settleRefusedUnitV1(ports({cancelled:()=>143}))).status).toBe(143);
 expect((await settleRefusedUnitV1(ports({first:{status:1}}))).status).toBe(1);
 expect((await settleRefusedUnitV1(ports({first:{status:101}}))).status).toBe(101);
});

test("cancellation during the refusal wait never starts another attempt",async()=>{let cancelled:number|undefined,attempts=0;const outcome=await settleRefusedUnitV1(ports({wait:async()=>{cancelled=143;},cancelled:()=>cancelled,attempt:async()=>{attempts++;return{status:0};}}));expect(outcome.status).toBe(143);expect(attempts).toBe(0);});

test("final-only parent-memory refusals keep dependency retries local while primary linked finals may offload",async()=>{
 for(const row of [{linked:false,primary:false,buildScript:false,remote:false},{linked:true,primary:true,buildScript:false,remote:true}]){
  let requests=0,attempts=0;
  const outcome=await settleRefusedUnitV1(ports({offload:async()=>{if(!offloadUnitModeAllowsV1("finals",row))return undefined;requests++;return {status:0};},attempt:async()=>{attempts++;return {status:0};}}));
  expect(outcome.status).toBe(0);expect(requests).toBe(row.remote?1:0);expect(attempts).toBe(row.remote?0:1);
 }
});

test("parent-memory retries share one bounded clock without killing an already running success",async()=>{
 const db=new Database(":memory:");try{for(const row of budgetVectors.cases){
  let now=row.initial,attempts=0;const messages:string[]=[];
  const result=await settleRefusedUnitV1(ports({startedAt:row.start,maximumWaitMilliseconds:row.budget,now:()=>now,pauseMilliseconds:row.pause,wait:async ms=>{now+=ms;},attempt:async()=>{const index=attempts++;now+=row.durations[index]??0;return{status:row.statuses[index]??0};},report:line=>messages.push(line)}));
  expect(result.status,row.name).toBe(row.status);expect(attempts,row.name).toBe(row.attempts);expect(now,row.name).toBe(row.time);
  const oracle=db.query("select (?1 >= ?2) as expired").get(now,row.budget) as {expired:number};expect(Boolean(oracle.expired),row.name).toBe(true);
  if(row.status===75)expect(messages.some(line=>line.includes("memory")&&line.includes("limit")),row.name).toBe(true);
 }}finally{db.close();}
});

test("the final fleet opportunity is bounded and a claimed remote result survives the cutoff",async()=>{
 let now=0,remote=0,local=0;
 const refused=await settleRefusedUnitV1(ports({startedAt:0,maximumWaitMilliseconds:100,now:()=>now,offload:async()=>{remote++;now+=120;return undefined;},attempt:async()=>{local++;return{status:75};}}));
 expect(refused.status).toBe(75);expect(remote).toBe(1);expect(local).toBe(0);
 now=100;remote=0;
 const done=await settleRefusedUnitV1(ports({startedAt:0,maximumWaitMilliseconds:100,now:()=>now,offload:async()=>{remote++;now+=120;return{status:0};}}));
 expect(done.status).toBe(0);expect(remote).toBe(1);
 now=0;remote=0;
 const late=await settleRefusedUnitV1(ports({startedAt:0,maximumWaitMilliseconds:100,now:()=>now,pauseMilliseconds:1,wait:async ms=>{now+=ms;},offload:async()=>{remote++;return undefined;},attempt:async()=>{now+=110;return{status:75};}}));
 expect(late.status).toBe(75);expect(remote).toBe(1);
});

test("the deadline retains the broker's actionable refusal context",async()=>{
 const result=await settleRefusedUnitV1({...ports(),first:{status:75,stderr:"compiler needs 6144 MiB; grant allows 4096 MiB"},startedAt:0,maximumWaitMilliseconds:10,now:()=>10});
 expect(result).toEqual({status:75,stderr:"compiler needs 6144 MiB; grant allows 4096 MiB"});
});
