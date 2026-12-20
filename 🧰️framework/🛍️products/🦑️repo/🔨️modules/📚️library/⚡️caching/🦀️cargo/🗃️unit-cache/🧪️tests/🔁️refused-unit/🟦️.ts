import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";import{tmpdir}from"node:os";import{awaitCompileAdmissionV1}from"../../⏳️admit/🟦️.ts";import{acquireSlotV1,tryAcquireSlotV1}from"../../🔒️lock/🟦️.ts";
import{join}from"node:path";
import unitSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import slotEvidenceVectors from "./slot-evidence.json" with {type:"json"};
import budgetVectors from "./retry-budget.json" with {type:"json"};
import retryOutput from "./retry-output.json" with {type:"json"};
import{offloadUnitModeAllowsV1}from"../../../../../🏗️build/🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts";
import{PARENT_MEMORY_EXIT_V1,retryCargoBuildOnTempfailV1,settleRefusedUnitV1,trackLocalAttemptV1}from"../../🔁️refused-unit/🟦️.ts";
import{ADMISSION_BOUNDS_V1,onlyTempfailV1,retryWhenTempfailV1,tempfailPauseV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import{failureLineV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import tempfailVectors from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/⌛️deadlines/tempfail.json" with {type:"json"};
import growthSchema from "../../../../../🏃️process/🦀️cargo/🛤️native/🌱️growth/🧬️schema/🔣️.json" with {type:"json"};
import{knownCostV1,shareFleetUnitV1,type FleetUnitV1}from"../../🛰️fleet/🟦️.ts";

test("sharing an unknown local cost never replaces a learned fleet cost",()=>{
 const root=mkdtempSync(join(process.cwd(),"cost-test-")),unit={root,slot:"ab123",client:{settings:{upload:false}}} as FleetUnitV1;
 try{
  expect(shareFleetUnitV1(unit,{claimed:undefined,costMs:undefined})).toBe(false);expect(knownCostV1(unit)).toBeUndefined();
  shareFleetUnitV1(unit,{claimed:undefined,costMs:37});expect(knownCostV1(unit)).toBe(37);
  shareFleetUnitV1(unit,{claimed:undefined,costMs:undefined});expect(knownCostV1(unit)).toBe(37);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("only a successful local attempt records its own monotonic duration",async()=>{
 let now=0,cost:number|undefined;const db=new Database(":memory:");
 try{
  const attempt=async(status:number,duration:number)=>trackLocalAttemptV1(async()=>{now+=duration;return{status};},()=>now,value=>{cost=value;});
  await attempt(75,10);expect(cost).toBeUndefined();now+=500;
  const remote=await settleRefusedUnitV1(ports({offload:async()=>({status:0})}));expect(remote.status).toBe(0);expect(cost).toBeUndefined();
  await attempt(75,20);now+=700;await attempt(0,37);
  const oracle=db.query("select ?2 - ?1 as elapsed").get(now-37,now) as {elapsed:number};expect(cost).toBe(oracle.elapsed);
 }finally{db.close();}
});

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
 const first={status:75,stderr:"compiler needs 6144 MiB; grant allows 4096 MiB"};
 const result=await settleRefusedUnitV1({...ports(),first,startedAt:0,maximumWaitMilliseconds:10,now:()=>10});
 expect(result).toEqual(first);
});

test("the tempfail bound comes from the admission schema and stays below the growth wait of the capacity decision",()=>{
 expect(ADMISSION_BOUNDS_V1.tempfailMilliseconds).toBe(120000);
 const wait=Number(/"waitMilliseconds":\s*(\d+)/u.exec(JSON.stringify(growthSchema,null,1))?.[1]);
 expect(wait).toBe(tempfailVectors.growthWaitMilliseconds);expect(ADMISSION_BOUNDS_V1.tempfailMilliseconds).toBeLessThan(wait);expect(wait).toBeLessThan(ADMISSION_BOUNDS_V1.queueMilliseconds);
});

test("a refused unit stops waiting at the tempfail bound and says so with the tag",async()=>{
 let now=0;const lines:string[]=[];
 const outcome=await settleRefusedUnitV1(ports({startedAt:0,now:()=>now,pauseMilliseconds:50_000,wait:async ms=>{now+=ms;},report:text=>lines.push(text),attempt:async()=>({status:PARENT_MEMORY_EXIT_V1})}));
 expect(outcome.status).toBe(75);expect(now).toBeLessThanOrEqual(ADMISSION_BOUNDS_V1.tempfailMilliseconds);
 expect(lines.some(text=>text.startsWith(ADMISSION_BOUNDS_V1.tempfailTag)&&text.includes(" / "))).toBe(true);
});

test("the failure rules and pauses equal the vectors the native session reads",()=>{
 for(const row of tempfailVectors.runs)expect(onlyTempfailV1(row.lines),row.name).toBe(row.onlyTempfail);
 for(const row of tempfailVectors.pauses)expect(tempfailPauseV1(row.round)).toBe(row.milliseconds);
 expect(failureLineV1("    Finished `dev` profile")).toBeUndefined();
});

test("a build that failed only on waiting units runs again, a real failure and a cancellation never do",async()=>{
 const waiting={status:101,onlyTempfail:true},broken={status:101,onlyTempfail:false};
 let runs=0;const waited:number[]=[],said:string[]=[];
 const ran=await retryWhenTempfailV1({run:async()=>{runs++;return runs<3?waiting:{status:0,onlyTempfail:false};},wait:async ms=>{waited.push(ms);},cancelled:()=>false,report:text=>said.push(text)});
 expect(ran.status).toBe(0);expect(runs).toBe(3);expect(waited).toEqual([5000,10000]);expect(said.length).toBe(2);expect(said[0]).toContain(" / ");
 runs=0;const real=await retryWhenTempfailV1({run:async()=>{runs++;return broken;},wait:async()=>undefined,cancelled:()=>false,report:()=>undefined});
 expect(real.status).toBe(101);expect(runs).toBe(1);
 let stop=false;runs=0;const cancelled=await retryWhenTempfailV1({run:async()=>{runs++;return waiting;},wait:async()=>{stop=true;},cancelled:()=>stop,report:()=>undefined});
 expect(cancelled.status).toBe(130);expect(runs).toBe(1);
 runs=0;const patient=await retryWhenTempfailV1({run:async()=>{runs++;return runs<=1000?waiting:{status:0,onlyTempfail:false};},wait:async()=>undefined,cancelled:()=>false,report:()=>undefined});
 expect(patient.status).toBe(0);expect(runs).toBe(1001);
});

test("a compile slot wait that reaches the tempfail bound ends the unit with a temporary failure instead of compiling without the slot",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"tempfail-slot-"))),holder=tryAcquireSlotV1(root,1),reports:string[]=[];
 try{
  expect(holder).toBeDefined();
  const bounds={slotMaximumWaitMilliseconds:60_000,tempfailMilliseconds:300},world={root,slots:1,crate:"c",since:Date.now(),environment:{},facts:undefined,alone:false,report:(text:string)=>{reports.push(text);},event:()=>undefined,bounds};
  const outcome=await awaitCompileAdmissionV1(world);
  expect(outcome.tempfail).toBe(true);expect(outcome.slot).toBeUndefined();expect(outcome.waitedMs).toBeGreaterThanOrEqual(300);expect(outcome.waitedMs).toBeLessThan(5000);
  expect(reports.some(text=>text.startsWith(ADMISSION_BOUNDS_V1.tempfailTag)&&text.includes(" / "))).toBe(true);
  const configured=await awaitCompileAdmissionV1({...world,bounds:{slotMaximumWaitMilliseconds:300,tempfailMilliseconds:60_000}});
  expect(configured.tempfail,"a wait that ends at its own, shorter bound keeps the old behaviour: compile without the slot").toBe(false);expect(configured.timedOut).toBe("slot");
 }finally{holder?.release();rmSync(root,{recursive:true,force:true});}
});

test("compile slot timeout records only the last bounded eligibility and broker preview",async()=>{
 const db=new Database(":memory:");
 try{
 for(const row of slotEvidenceVectors){
  const root=realpathSync(mkdtempSync(join(tmpdir(),"timeout-evidence-"))),holder=tryAcquireSlotV1(root,1)!;
  const abort=new AbortController(),reports:string[]=[],reasons:string[]=[];
  const old=row.older==="valid"?acquireSlotV1(root,1,{since:0,signal:abort.signal,maximumWaitMilliseconds:5000}).catch(()=>undefined):undefined;
  try{
   if(row.older==="unreadable")writeFileSync(join(root,unitSchema.definitions.Policy.const.layout.tickets,"000000000000000-unreadable"),"{");
   const result=await awaitCompileAdmissionV1({root,slots:1,crate:"c",since:Date.now(),environment:{},facts:undefined,alone:false,
    report:text=>reports.push(text),event:(_,reason)=>{if(reason)reasons.push(reason);},bounds:{slotMaximumWaitMilliseconds:60_000,tempfailMilliseconds:150}});
   expect(result.tempfail,row.name).toBe(true);
   const marker=" [slot-eligibility] ",evidence=reasons.filter(reason=>reason.includes(marker));
   expect(evidence,row.name).toHaveLength(1);
   const view=JSON.parse(evidence[0]!.split(marker)[1]!);
   expect(view,row.name).toEqual(row.expected);
   expect(db.query("select json(?1) compact").get(JSON.stringify(view)),row.name).toEqual({compact:JSON.stringify(row.expected)});
   expect(reports.some(line=>line.startsWith(ADMISSION_BOUNDS_V1.tempfailTag)&&line.includes(" / "))).toBe(true);
   expect(reports.some(line=>line.includes(marker))).toBe(false);
  }finally{abort.abort();await old;holder.release();rmSync(root,{recursive:true,force:true});}
 }
 }finally{db.close();}
});

test("the same bound comes from the admission schema for the slot wait and a Cargo build step runs again only on tempfail",async()=>{
 const{COMPILE_WAIT_BOUNDS_V1}=await import("../../⏳️admit/🟦️.ts");
 expect(COMPILE_WAIT_BOUNDS_V1.tempfailMilliseconds).toBe(ADMISSION_BOUNDS_V1.tempfailMilliseconds);
 let runs=0;const waited:number[]=[],said:string[]=[];
 await retryCargoBuildOnTempfailV1(async seen=>{runs++;if(runs<3){seen("[admission-tempfail] waited 120 s");seen("  process didn't exit successfully: `rustc` (exit status: 75)");throw Error("cargo failed");}},{cancelled:()=>false,report:text=>said.push(text),wait:async ms=>{waited.push(ms);}});
 expect(runs).toBe(3);expect(waited).toEqual([5000,10000]);expect(said.length).toBe(2);
 runs=0;await expect(retryCargoBuildOnTempfailV1(async seen=>{runs++;seen("error[E0425]: no");throw Error("compile error");},{cancelled:()=>false,report:()=>undefined,wait:async()=>undefined})).rejects.toThrow("compile error");expect(runs).toBe(1);
});

test("Cargo retry consumes summarized output without retaining child diagnostics",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of retryOutput){
   const verdict=db.query("SELECT coalesce(max(json_extract(value,'$[1]'))=1,0) AND NOT coalesce(min(json_extract(value,'$[1]'))=0,0) AS retry FROM json_each(?)").get(JSON.stringify(row.lines)) as {retry:number};
   expect(Boolean(verdict.retry),row.name).toBe(row.retry);
   let decisions=0;
   const outcome=await retryWhenTempfailV1({
    run:async()=>++decisions===1?{status:101,onlyTempfail:Boolean(verdict.retry)}:{status:0,onlyTempfail:false},
    wait:async()=>{},cancelled:()=>false,report:()=>{},
   });
   expect(outcome.status,row.name).toBe(row.retry?0:101);
   let attempts=0;
   const failure=Error(row.name);
   const build=retryCargoBuildOnTempfailV1(async seen=>{
    if(++attempts>1)return;
    for(let i=0;i<2000;i++)seen("compiler progress "+i);
    for(const [line,fact] of row.lines){expect(failureLineV1(String(line))??null,row.name).toBe(fact);seen(String(line));}
    throw failure;
   },{cancelled:()=>false,report:()=>{},wait:async()=>{}});
   if(row.retry)await build;
   else await expect(build).rejects.toBe(failure);
   expect(attempts,row.name).toBe(row.retry?2:1);
  }
 }finally{db.close();}
});
