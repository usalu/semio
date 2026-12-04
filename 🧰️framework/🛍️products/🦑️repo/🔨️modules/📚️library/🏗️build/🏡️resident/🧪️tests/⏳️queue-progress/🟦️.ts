/** ⏳️ Contract (loads of other slices of one checkout run side by side, bound only by the worker maximum; loads of the same slice are one load, see `../🤝️slice-share`): a slice load that waits for a free worker is not silent: it reports a queue decision on every heartbeat, in English and German, starts when a worker is free, and a queued load whose client left never starts a worker.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {shrinkBoundedCachesV1} from "../../../🧊️bounded/🟨️.mjs";
import checkout from "./🔖️checkout.json" with {type:"json"};
import checkoutSchema from "./🧬️schema/🔖️checkout.json" with {type:"json"};
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {HOST_POLICY_V1,renderTextV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number};
const harness=(maximum:number|(()=>number))=>{
 const started:string[]=[],finish=new Map<string,()=>void>();
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum,heartbeatMilliseconds:20,graceMilliseconds:50,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,wardenHold:()=>undefined,
  reaper:{reap:async()=>0,killNow:()=>undefined},
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:(_url:URL,data)=>{const name=String(data.name);const listeners:Record<string,(value:unknown)=>void>={};started.push(name);finish.set(name,()=>listeners.message?.({type:"done",graph:{}}));return{pid:undefined,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>0};}});
 return{pool,started,finish};
};
const until=async(check:()=>boolean)=>{for(let wait=0;!check()&&wait<200;wait++)await new Promise(done=>setTimeout(done,10));expect(check()).toBe(true);};

test("loads of different slices of one checkout run side by side up to the worker maximum, the next one waits for a worker",async()=>{
 const{pool,started,finish}=harness(2),queue:any[]=[];
 const first=pool.run({root:"/tmp/queue",name:"first",arguments:["exec","--projects=p1"]}),second=pool.run({root:"/tmp/queue",name:"second",arguments:["exec","--projects=p2"]}),third=pool.run({root:"/tmp/queue",name:"third",arguments:["exec","--projects=p3"]},{onProgress:(_ms:number,detail:any)=>{if(detail?.phase==="queue")queue.push(detail.decision);}});
 await until(()=>started.length===2&&queue.length>=2);
 expect(started).toEqual(["first","second"]);expect(queue.every(decision=>decision.key==="queued-pool"&&decision.used===2&&decision.budget===2&&decision.limit===1)).toBe(true);
 finish.get("first")!();await first;await until(()=>started.length===3);expect(started).toEqual(["first","second","third"]);
 finish.get("second")!();finish.get("third")!();await Promise.all([second,third]);await pool.close();
});

test("a load of another checkout waits for a free worker and says so in both languages",async()=>{
 const{pool,started,finish}=harness(1),queue:any[]=[];
 const first=pool.run({root:"/tmp/one",name:"one"}),second=pool.run({root:"/tmp/two",name:"two"},{onProgress:(_ms:number,detail:any)=>{if(detail?.phase==="queue")queue.push(detail.decision);}});
 await until(()=>queue.length>=2);
 expect(started).toEqual(["one"]);expect(queue.every(decision=>decision.key==="queued-pool"&&decision.used===1&&decision.budget===1&&decision.limit===1)).toBe(true);
 finish.get("one")!();await first;await until(()=>started.length===2);finish.get("two")!();await second;await pool.close();
 const text=renderTextV1("host-slice-owners-queued-pool",{seconds:9,phase:"queue",done:0,total:0,owners:"",used:1,budget:1,kind:"",limit:1},["en","de"])!;
 for(const language of["en","de"] as const)expect(text[language]).not.toMatch(/\{[a-z]+\}/u);
 expect(text.en).toContain("1 of 1 pool slots occupied, 1 load(s) waiting including this one");expect(text.de).toContain("1 von 1 Pool-Plätzen belegt, 1 Ladung(en) warten einschließlich dieser");
});

test("a queued load whose client left starts nothing and a later load takes the freed worker",async()=>{
 const{pool,started,finish}=harness(1),controller=new AbortController();
 const first=pool.run({root:"/tmp/leave",name:"first",arguments:["exec","--projects=p1"]}),leaving=pool.run({root:"/tmp/leave",name:"leaving",arguments:["exec","--projects=p2"]},{signal:controller.signal}),third=pool.run({root:"/tmp/leave",name:"third",arguments:["exec","--projects=p3"]});
 await until(()=>started.length===1);controller.abort(new Error("gone"));
 const error:any=await leaving.then(()=>undefined,reason=>reason);expect(error.message).toBe("gone");
 await new Promise(done=>setTimeout(done,60));expect(started).toEqual(["first"]);
 finish.get("first")!();await first;await until(()=>started.length===2);expect(started).toEqual(["first","third"]);
 finish.get("third")!();await third;await pool.close();
});

for(const pressure of ["cache trimming","unrelated checkout churn"])test(pressure+" leaves live checkout loads side by side, bound by the worker maximum",async()=>{
 expect(new Ajv({strict:true}).validate(checkoutSchema,checkout)).toBe(true);
 const {pool,started,finish}=harness(checkout.maximumWorkers),controller=new AbortController(),pending:Promise<unknown>[]=[],db=new Database(":memory:");
 const [leader,follower,independent]=checkout.requests;
 const start=(request:typeof leader)=>{
  const result=pool.run(request,{signal:controller.signal});
  pending.push(result);
  void result.catch(()=>undefined);
  return result;
 };
 try{
  const first=start(leader!);
  await until(()=>started.length===1);
  if(pressure==="cache trimming")shrinkBoundedCachesV1(0);
  else{
   for(let index=0;index<checkout.unrelatedLoads;index++){
    const name="transient-"+index,visit=start({...independent!,root:independent!.root+"/"+index,name});
    await until(()=>finish.has(name));
    finish.get(name)!();await visit;
   }
  }
  const baseline=started.length,second=start(follower!),other=start(independent!),running=db.query<{count:number},[number,number]>("select min(?1,?2) count").get(checkout.maximumWorkers,2)!.count;
  await until(()=>started.length===baseline+running-1);
  await new Promise(done=>setTimeout(done,60));
  expect(started.slice(baseline)).toEqual([follower!.name]);
  finish.get(leader!.name)!();await first;
  await until(()=>started.includes(independent!.name));
  finish.get(follower!.name)!();finish.get(independent!.name)!();
  await Promise.all([second,other]);
  expect(pool.busy()).toBe(0);
 }finally{controller.abort(new Error("checkout test ended"));await Promise.allSettled(pending);await pool.close();db.close();}
});

const untilGrowth=async(check:()=>boolean)=>{const end=Date.now()+15000;while(!check()&&Date.now()<end)await new Promise(done=>setTimeout(done,20));expect(check()).toBe(true);};

test("queued loads fill newly available dynamic slots by priority and skip cancelled clients",async()=>{
 const fixture=(await import("./📈️growth.json",{with:{type:"json"}})).default,controller=new AbortController(),cancel=new AbortController();let maximum=fixture.initial;
 expect(new Ajv({strict:true}).validate(JSON.parse(readFileSync(new URL("./📈️growth-schema.json",import.meta.url),"utf8")),fixture)).toBe(true);
 const {pool,started,finish}=harness(()=>maximum),pending:Promise<unknown>[]=[],db=new Database(":memory:");
 const start=(name:string,priority=5,signal=controller.signal)=>{const result=pool.run({root:"/growth/"+name,name,priority},{signal});pending.push(result);void result.catch(()=>{});return result;};
 try{
  start("first");start("second");await untilGrowth(()=>started.length===fixture.initial);
  for(const row of fixture.requests)start(row.name,row.priority,row.name==="cancelled"?cancel.signal:controller.signal);
  await new Promise(done=>setTimeout(done,80));expect(started).toEqual(["first","second"]);cancel.abort(Error("cancelled"));
  maximum=fixture.grown;await untilGrowth(()=>started.length===fixture.grown);
  const expected=db.query<{name:string},[string]>("select json_extract(value,'$.name') name from json_each(?1) where json_extract(value,'$.name') <> 'cancelled' order by json_extract(value,'$.priority') limit 2").all(JSON.stringify(fixture.requests)).map(row=>row.name);
  expect(expected).toEqual(fixture.expected);expect(started.slice(2)).toEqual(expected);expect(started).not.toContain("cancelled");
  finish.get("first")!();await untilGrowth(()=>started.includes(fixture.remaining));
 }finally{controller.abort(Error("finished"));cancel.abort();await Promise.allSettled(pending);await pool.close();db.close();}
},30000);

test("queue polling ends on cancellation and a reduced limit does not over-admit",async()=>{
 let maximum=2,pumps=0;const actualSet=globalThis.setInterval,actualClear=globalThis.clearInterval,tracked=new Set<ReturnType<typeof setInterval>>();
 globalThis.setInterval=((fn:TimerHandler,...args:unknown[])=>{const timer=(actualSet as any)(fn,...args);if(typeof fn==="function"&&fn.name==="pump"){tracked.add(timer);pumps++;}return timer;}) as typeof setInterval;
 globalThis.clearInterval=((timer:ReturnType<typeof setInterval>)=>{tracked.delete(timer);return actualClear(timer);}) as typeof clearInterval;
 const {pool,started,finish}=harness(()=>maximum),control=new AbortController(),cancel=new AbortController(),pending:Promise<unknown>[]=[];
 const start=(name:string,signal=control.signal)=>{const run=pool.run({root:"/shrink/"+name,name},{signal});pending.push(run);void run.catch(()=>{});return run;};
 try{
  start("first");start("second");await untilGrowth(()=>started.length===2);start("cancel",cancel.signal);await untilGrowth(()=>tracked.size===1);cancel.abort(Error("gone"));await untilGrowth(()=>tracked.size===0);expect(pumps).toBe(1);
  start("third");await untilGrowth(()=>tracked.size===1);maximum=1;finish.get("first")!();await new Promise(done=>setTimeout(done,100));expect(started).toEqual(["first","second"]);finish.get("second")!();await untilGrowth(()=>started.includes("third"));await untilGrowth(()=>tracked.size===0);
 }finally{control.abort(Error("finished"));cancel.abort();await Promise.allSettled(pending);await pool.close();globalThis.setInterval=actualSet;globalThis.clearInterval=actualClear;}
},30000);

test("queued clients see the occupied slot phase without owner identities",async()=>{
 const {sliceProgressTextKeyV1}=await import("../../🏛️service/🌐️host/🟨️.mjs");
 expect(sliceProgressTextKeyV1({key:"queued-pool",kind:"unknown"})).toBe("host-slice-owners-queued-pool");
 const {pool,started,finish}=harness(1),queued=Promise.withResolvers<any>(),controller=new AbortController();
 const first=pool.run({root:"/phase/first",name:"first"},{signal:controller.signal});
 const second=pool.run({root:"/phase/second",name:"second"},{signal:controller.signal,onProgress:(_ms:number,detail:any)=>{if(detail?.decision?.key==="queued-pool")queued.resolve(detail.decision);}});
 try{
  await until(()=>started.length===1);
  const row=await queued.promise;
  expect(row).toMatchObject({key:"queued-pool",used:1,budget:1,limit:1,kind:"worker"});
  const message=renderTextV1(sliceProgressTextKeyV1(row),{seconds:1,used:1,budget:1,kind:row.kind,limit:1},["en","de"])!;
  for(const language of ["en","de"] as const){expect(message[language]).not.toMatch(/\{[a-z]+\}/u);expect(message[language]).not.toContain("/phase/first");}
  finish.get("first")!();await first;await until(()=>started.length===2);finish.get("second")!();await second;
 }finally{controller.abort(Error("finished"));await Promise.allSettled([first,second]);await pool.close();}
},10000);

test("host admission waiting does not occupy a worker or duplicate a shared scan",async()=>{
 const fixture=(await import("./📦️admission.json",{with:{type:"json"}})).default;
 const schema=JSON.parse(readFileSync(new URL("./🧬️schema/📦️admission.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 const oracle=db.query<{name:string},[string,number]>("select json_extract(value,'$.name') name from json_each(?1) where json_extract(value,'$.minimumMegabytes') <= ?2 order by key").all(JSON.stringify(fixture.requests),fixture.availableMegabytes);
 db.close();
 expect(oracle.map(row=>row.name)).toEqual(fixture.startOrder);
 const starts:string[]=[],finishes=new Map<string,()=>void>(),requests:number[]=[],releases:number[]=[],heavy=new AbortController(),control=new AbortController(),pending:Promise<unknown>[]=[];
 const peakByRoot=new Map(fixture.requests.map(row=>["/admission/"+row.name,Math.floor(row.minimumMegabytes/1.15)]));
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused"),maximum:1,heartbeatMilliseconds:10,hostMegabytes:fixture.hostMegabytes,unlearnedMegabytes:1024,elasticity:{...elasticity,minimumMegabytes:1024},
  wardenHold:()=>undefined,reaper:{reap:async()=>0,killNow:()=>undefined},
  learned:{read:(root?:string)=>peakByRoot.get(root??"")??0,write:()=>undefined},
  reserve:async({megabytes,minimumMegabytes,signal})=>{
   requests.push(megabytes);
   if(megabytes>fixture.availableMegabytes)return await new Promise((_resolve,reject)=>signal?.addEventListener("abort",()=>reject(signal.reason),{once:true}));
   return {megabytes,attach:()=>undefined,release:()=>releases.push(minimumMegabytes)};
  },
  createWorker:(_url,data)=>{const name=String(data.name),listeners:Record<string,(value:unknown)=>void>={};starts.push(name);finishes.set(name,()=>listeners.message?.({type:"done",graph:{}}));return{on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>0};},
 });
 const start=(name:string,signal=control.signal)=>{const run=pool.run({root:"/admission/"+name,name},{signal});pending.push(run);void run.catch(()=>undefined);return run;};
 try{
  start("heavy",heavy.signal);await until(()=>requests.length===1);
  expect(pool.stats()).toMatchObject({active:0,queued:1});expect(pool.busy()).toBe(1);
  const fitting=start("fitting"),joined=start("fitting"),later=start("later");
  await until(()=>starts.length===1);
  expect(starts).toEqual(["fitting"]);
  expect(pool.stats()).toMatchObject({active:1,queued:2,joined:1});
  heavy.abort(Error("caller left"));await until(()=>pool.busy()===2);
  finishes.get("fitting")!();await Promise.all([fitting,joined]);
  await until(()=>starts.length===2);finishes.get("later")!();await later;
  expect(starts).toEqual(fixture.startOrder);expect(pool.busy()).toBe(0);
  expect(releases.length).toBeGreaterThanOrEqual(2);
 }finally{heavy.abort(Error("fixture finished"));control.abort(Error("fixture finished"));await Promise.allSettled(pending);await pool.close();}
});

test("a late grant is returned while the worker is busy and rebooked with the original age",async()=>{
 const deferred=Promise.withResolvers<void>(),gone=Promise.withResolvers<void>(),controller=new AbortController(),starts:string[]=[],finishes=new Map<string,()=>void>(),ages:(number|undefined)[]=[],events:string[]=[];
 let clock=100;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused"),maximum:1,heartbeatMilliseconds:10,hostMegabytes:16384,unlearnedMegabytes:1024,elasticity,wallNow:()=>clock,
  wardenHold:()=>undefined,reaper:{reap:async()=>0,killNow:()=>undefined},
  reserve:async({megabytes,parentGrant,queuedSinceMs})=>{
   const deferredGrant=parentGrant==="waiting";
   if(deferredGrant){ages.push(queuedSinceMs);if(ages.length===1)await deferred.promise;}
   return{megabytes,attach:()=>undefined,release:()=>events.push("released "+parentGrant)};
  },
  createWorker:(_url,data)=>{const name=String(data.name),listeners:Record<string,(value:unknown)=>void>={};starts.push(name);finishes.set(name,()=>listeners.message?.({type:"done",graph:{}}));return{on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>{if(name==="running")await gone.promise;return 0;}};},
 });
 const start=(name:string)=>pool.run({root:"/race/"+name,name,grant:name},{signal:controller.signal}),pending:Promise<unknown>[]=[];
 try{
  const waiting=start("waiting");pending.push(waiting);void waiting.catch(()=>undefined);await until(()=>ages.length===1);
  const running=start("running");pending.push(running);void running.catch(()=>undefined);await until(()=>starts.includes("running"));
  clock=200;deferred.resolve();await until(()=>events.includes("released waiting"));
  expect(ages).toEqual([100]);expect(starts).toEqual(["running"]);
  finishes.get("running")!();
  await new Promise(done=>setTimeout(done,30));
  expect(ages).toEqual([100]);expect(starts).toEqual(["running"]);
  gone.resolve();await running;await until(()=>starts.includes("waiting"));
  expect(ages).toEqual([100,100]);finishes.get("waiting")!();await waiting;
  expect(starts).toEqual(["running","waiting"]);
 }finally{deferred.resolve();gone.resolve();controller.abort(Error("fixture finished"));await Promise.allSettled(pending);await pool.close();}
});
