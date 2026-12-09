/** 🪫️ Contract: a slice worker whose process tree stays under half of its granted memory for the declared time gives the surplus back into its own grant (never more often than the declared maximum and never below the floor), keeps running on the same process, and is judged against the smaller grant afterwards; a worker is never started while the host warden holds the machine, and the wait is audible to the client and ends with the hold or the cancellation.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../../🧠️memory/🪫️retention/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {RETENTION_POLICY_V1} from "../../../🧠️memory/🪫️retention/🟨️.mjs";
import {renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import retry from "./📈️retry.json" with {type:"json"};
delete process.env.SEMIO_HOST_CAPACITY;

import {sliceQuietSinceV1} from "../../🏛️service/🌐️host/🟨️.mjs";

const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number;leanBasisPoints:number},guard=HOST_POLICY_V1.slicePlanGuard as {reserveMegabytes:number;ceilingBasisPoints:number;settleWaitMilliseconds:number},MiB=1048576;
const wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
type Ask={signal?:AbortSignal;megabytes:number;minimumMegabytes?:number;floorMegabytes?:number};
type Fake={emit:(event:string,...values:unknown[])=>void;calls:string[]};

const harness=(options:{footprint:number|(()=>number);grant:number|((ask:Ask,index:number)=>number|Promise<number>);disableGrowth?:boolean;retention?:Record<string,number>|null;held?:()=>{level:string;trigger:string}|undefined;withShrink?:boolean}) => {
 const workers:Fake[]=[],asks:Ask[]=[],cuts:number[]=[],claimed:{grantMegabytes?:number;stopped:boolean}[]=[],progress:string[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:20,hostMegabytes:65536,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},hostPressure:()=>"normal",report:()=>undefined,retention:options.retention===undefined?{...RETENTION_POLICY_V1,afterMilliseconds:60}:options.retention,wardenHold:options.held??(()=>undefined),awaitCalm:async()=>0,
  ...options.disableGrowth?{growth:{...HOST_POLICY_V1.sliceGrantGrowth,maximum:0}}:{},
  claims:{claim:(_pid:number,facts:{grantMegabytes?:number;stopped:boolean})=>{claimed.push(facts);},release:()=>undefined},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{asks.push(ask);const granted=typeof options.grant==="number"?options.grant:await options.grant(ask,asks.length);return{megabytes:granted,attach:()=>undefined,grow:async(more:Ask)=>more.megabytes,...options.withShrink===false?{}:{shrink:async(kept:number)=>{cuts.push(kept);return granted-kept;}},release:()=>undefined};},
  observe:async()=>typeof options.footprint==="number"?options.footprint:options.footprint(),
  createWorker:()=>{const listeners:Record<string,(...values:unknown[])=>void>={},calls:string[]=[],fake:Fake={emit:(event,...values)=>listeners[event]?.(...values),calls};workers.push(fake);
   return{pid:4343,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:()=>true,suspend:()=>{calls.push("suspend");},resume:()=>{calls.push("resume");},terminate:async()=>{calls.push("terminate");return 0;}};}});
 const next=async(count:number)=>{for(let tries=0;workers.length<count&&tries<400;tries++)await wait(10);return workers[count-1];};
 return{pool,workers,asks,cuts,claimed,progress,next};
};

test("a worker tree far under its grant gives the surplus back once, keeps the floor, keeps running on the same process and is claimed with the smaller grant",async()=>{
 const{pool,workers,cuts,claimed,next}=harness({footprint:600,grant:4096}),run=pool.run({root:"/tmp/shrink"},{}),first=await next(1);
 for(let tries=0;cuts.length<1&&tries<400;tries++)await wait(10);
 await wait(200);
 expect(cuts).toEqual([RETENTION_POLICY_V1.floorMegabytes]);
 expect(first!.calls).not.toContain("terminate");expect(first!.calls).not.toContain("suspend");
 expect(claimed.at(-1)).toMatchObject({grantMegabytes:RETENTION_POLICY_V1.floorMegabytes,stopped:false});
 first!.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
 expect(workers).toHaveLength(1);expect(pool.stats().shrunk).toBe(1);
});

test("a retried slice keeps its measured floor even through another idle period",async()=>{
 const db=new Database(":memory:");
 let minimum:number;
 try{minimum=(db.query("select (?1 * ?2 + 9999) / 10000 as megabytes").get(retry.measuredMegabytes,HOST_POLICY_V1.sliceGrantGrowth.headroomBasisPoints) as {megabytes:number}).megabytes;}
 finally{db.close();}
 expect(minimum).toBe(retry.minimumMegabytes);
 let footprint=retry.idleMegabytes;
 const {pool,workers,asks,cuts,next}=harness({footprint:()=>footprint,disableGrowth:true,grant:(_ask,index)=>{if(index===2)footprint=retry.idleMegabytes;return index===1?retry.initialMegabytes:retry.fittingMegabytes;}});
 const controller=new AbortController(),run=pool.run({root:"/tmp/measured-retry"},{signal:controller.signal});
 try{
  await next(1);
  for(let tries=0;cuts.length===0&&tries<300;tries++)await wait(10);
  expect(cuts).toEqual([retry.idleFloorMegabytes]);
  footprint=retry.measuredMegabytes;
  const second=await next(2);
  expect(asks[1]).toMatchObject({minimumMegabytes:minimum,floorMegabytes:minimum});
  expect(asks[1]!.megabytes).toBeGreaterThan(retry.fittingMegabytes);
  for(let tries=0;cuts.length<2&&tries<300;tries++)await wait(10);
  expect(cuts).toEqual([retry.idleFloorMegabytes,minimum]);
  footprint=retry.measuredMegabytes;
  await wait(100);
  expect(workers).toHaveLength(2);
  second!.emit("message",{type:"done",graph:{ok:true}});
  expect(await run).toEqual({graph:{ok:true}});
 }finally{controller.abort();await run.catch(()=>undefined);await pool.close();}
});

test("cancelling while a measured retry waits for capacity does not start another worker",async()=>{
 const entered=Promise.withResolvers<Ask>(),controller=new AbortController();
 const {pool,workers}=harness({footprint:retry.measuredMegabytes,disableGrowth:true,grant:(ask,index)=>{
  if(index===1)return retry.idleFloorMegabytes;
  entered.resolve(ask);
  return new Promise((_resolve,reject)=>ask.signal!.addEventListener("abort",()=>reject(ask.signal!.reason),{once:true}));
 }});
 const run=pool.run({root:"/tmp/measured-retry-cancel"},{signal:controller.signal});
 try{
  expect(await entered.promise).toMatchObject({minimumMegabytes:retry.minimumMegabytes,floorMegabytes:retry.minimumMegabytes});
  controller.abort(new Error("reader cancelled"));
  await expect(run).rejects.toThrow("reader cancelled");
  expect(workers).toHaveLength(1);
 }finally{controller.abort();await run.catch(()=>undefined);await pool.close();}
});

test("a tree near its grant, a reservation that cannot shrink and a disabled policy keep the whole reservation",async()=>{
 for(const options of [{footprint:3000,grant:4096},{footprint:600,grant:4096,withShrink:false},{footprint:600,grant:4096,retention:null}]){
  const{pool,cuts,next,claimed}=harness(options),run=pool.run({root:"/tmp/keep"},{}),first=await next(1);
  await wait(250);
  expect(cuts).toEqual([]);expect(claimed.every(row=>row.grantMegabytes===4096)).toBe(true);
  first!.emit("message",{type:"done",graph:{}});await run;await pool.close();
  expect(pool.stats().shrunk).toBe(0);
 }
});

test("no worker is started while the warden holds the machine: the wait is audible and ends with the hold",async()=>{
 let held:typeof retry.wardenHold|undefined=retry.wardenHold;
 const {pool,workers,asks,next}=harness({footprint:600,grant:4096,held:()=>held});
 const seen:{used:number;kind?:string;cause?:string}[]=[];
 const run=pool.run({root:"/tmp/held"},{onProgress:(_ms:number,event:{decision?:{key:string;used:number;kind?:string;cause?:string}})=>{
  if(event.decision?.key==="warden-held")seen.push(event.decision);
 }});
 await wait(750);
 expect(workers).toHaveLength(0);expect(asks).toHaveLength(0);
 expect(seen[0]).toMatchObject({kind:retry.wardenHold.level,cause:retry.wardenHold.trigger});
 expect(seen.at(-1)?.used).toBeGreaterThan(0);
 for(const used of [seen.at(-1)!.used,retry.wardenWaitSeconds]){
  const notice=renderBothV1("host-slice-owners-warden-held",{seconds:0,...seen[0],used});
  expect(notice?.en).toContain(used+" s");expect(notice?.de).toContain(used+" s");
  expect(notice?.en).toContain("danger, signal compressed");expect(notice?.de).toContain("danger, Signal compressed");
 }
 held=undefined;
 const first=await next(1);expect(first).toBeDefined();
 first!.emit("message",{type:"done",graph:{}});await run;await pool.close();
});

test("a load that is cancelled while the warden holds the machine ends without ever starting a worker",async()=>{
 const controller=new AbortController(),{pool,workers,asks}=harness({footprint:600,grant:4096,held:()=>retry.wardenHold}),run=pool.run({root:"/tmp/held-cancel"},{signal:controller.signal});
 await wait(100);controller.abort(new Error("client gone"));
 await expect(run).rejects.toThrow("client gone");await pool.close();
 expect(workers).toHaveLength(0);expect(asks).toHaveLength(0);
});

test("a warden hold or predecessor wait clears the silent-worker clock",()=>{
 const db=new Database(":memory:");
 try{
  for(const [phase,key,observed,quiet] of retry.quietClock){
   const expected=quiet as number|null;
   const oracle=db.query("SELECT CASE WHEN ?1='queue' OR ?2 IN ('warden-held','predecessor') OR ?3 THEN NULL ELSE 12 END since").get(phase,key,observed) as {since:number|null};
   expect(oracle.since).toBe(expected);
   expect(sliceQuietSinceV1(12,37,{phase,decision:{key}},Boolean(observed))??null).toBe(expected);
  }
  expect(sliceQuietSinceV1(undefined,37,{phase:"loading"},false)).toBe(37);
 }finally{db.close();}
});

test("a guard hold never delays a worker of an existing grant, a danger hold waits, a guard hold without a grant waits for the gate",async()=>{
 const granted=harness({footprint:600,grant:4096,held:()=>({level:"guard",trigger:"pressure"})}),run=granted.pool.run({root:"/tmp/guard-granted",grant:"plan-grant"},{});
 const first=await granted.next(1);expect(first).toBeDefined();
 first!.emit("message",{type:"done",graph:{}});await run;await granted.pool.close();
 for(const [name,level,grant] of [["danger-granted","danger","plan-grant"],["guard-new","guard",undefined]] as const){
  const held=harness({footprint:600,grant:4096,held:()=>({level,trigger:"pressure"})}),stuck=held.pool.run({root:"/tmp/"+name,...grant===undefined?{}:{grant}},{signal:AbortSignal.timeout(600)});
  await wait(400);expect(held.workers).toHaveLength(0);
  await expect(stuck).rejects.toThrow();await held.pool.close();
 }
});
