import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./component-growth-retry-fixture.json" with {type:"json"};
import { ParentComponentMemoryV1, runPassesInJobSlotsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts";

test("only an exact parent timeout shortens the next matching growth probe", async () => {
 const db = new Database(":memory:");
 try { for (const row of fixture) {
  let parent=1000, calls=0; const waits:number[]=[];
  const memory=new ParentComponentMemoryV1(parent,0,{ceilingMegabytes:10000,waitMilliseconds:900000,retryWaitMilliseconds:30000,exact:row.exact,authenticated:()=>row.exact,refresh:()=>parent,declare:()=>{},acquire:async(extra,_signal,recalculate,wait,retry)=>{const queued=recalculate!();waits.push(retry&&retry.queuedMegabytes===queued&&retry.valid()?retry.waitMilliseconds:wait!);calls++;return calls===1?{reason:row.first,queuedMegabytes:queued}:{reason:"authentication"};}} as any);
  expect(await memory.acquire(4000)).toBe(false);parent=row.parentAfter;memory.refresh();expect(await memory.acquire(row.secondRequired)).toBe(false);
  const oracle=db.query("select case when ?1=1 and ?2=\x27timeout\x27 and ?3=1000 and ?4=4000 then 30000 else 900000 end as wait").get(Number(row.exact),row.first,row.parentAfter,row.secondRequired) as {wait:number};
  expect(waits).toEqual([900000,oracle.wait]);expect(oracle.wait).toBe(row.expectedWait);
 } } finally {db.close();}
});


test("unwitnessed timeout and changed parent authority never shorten growth",async()=>{
 let auth=true;const waits:number[]=[];let calls=0;
 const memory=new ParentComponentMemoryV1(1000,0,{ceilingMegabytes:10000,waitMilliseconds:900000,retryWaitMilliseconds:30000,exact:true,authenticated:()=>auth,refresh:()=>1000,declare:()=>{},acquire:async(extra,_signal,recalculate,wait,retry)=>{const queued=recalculate!();waits.push(retry&&retry.queuedMegabytes===queued&&retry.valid()?retry.waitMilliseconds:wait!);calls++;return calls===1?{reason:"timeout"}:{reason:"timeout",queuedMegabytes:3000};}});
 expect(await memory.acquire(4000)).toBe(false);expect(await memory.acquire(4000)).toBe(false);auth=false;expect(await memory.acquire(4000)).toBe(false);
 expect(waits).toEqual([900000,900000,900000]);
});

test("successful growth clears the hint and is released once",async()=>{
 let calls=0, parent=1000, released=0;const waits:number[]=[];
 const memory=new ParentComponentMemoryV1(parent,0,{ceilingMegabytes:10000,waitMilliseconds:900000,retryWaitMilliseconds:30000,exact:true,authenticated:()=>true,refresh:()=>parent,declare:()=>{},acquire:async(extra,_signal,recalculate,wait,retry)=>{const queued=recalculate!();waits.push(retry&&retry.queuedMegabytes===queued&&retry.valid()?retry.waitMilliseconds:wait!);calls++;return calls===1?{reason:"timeout",queuedMegabytes:3000}:calls===2?{release:()=>{released++;},megabytes:3000}:{reason:"authentication"};}});
 expect(await memory.acquire(4000)).toBe(false);expect(await memory.acquire(4000)).toBe(true);expect(await memory.acquire(4500)).toBe(false);expect(waits).toEqual([900000,30000,900000]);memory.releaseGrowth();expect(released).toBe(1);
});


test("two scheduled passes each ask the gate then run alone",async()=>{
 const waits:number[]=[],routes:string[]=[];
 const memory=new ParentComponentMemoryV1(1000,0,{ceilingMegabytes:10000,waitMilliseconds:900000,retryWaitMilliseconds:30000,exact:true,authenticated:()=>true,refresh:()=>1000,declare:()=>{},acquire:async(extra,_signal,recalculate,wait,retry)=>{const queued=recalculate!();waits.push(retry&&retry.queuedMegabytes===queued&&retry.valid()?retry.waitMilliseconds:wait!);return{reason:"timeout",queuedMegabytes:extra};}});
 await runPassesInJobSlotsV1([{id:"first",target:"wasm32-wasip2"},{id:"second",target:"wasm32-wasip2"}],{jobs:1,check:()=>{},parentMemory:memory,local:{maximum:1,peak:()=>4000,floorMegabytes:0,sample:async()=>({availableMegabytes:8000,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:1},run:async(pass,slot)=>{routes.push(pass.id+":"+slot);}});
 expect(waits).toEqual([900000,30000]);expect(routes).toEqual(["first:local","second:local"]);
});


test("parent changes during rebooking invalidate the pending short hint",async()=>{
 let parent=1000,calls=0;const actual:number[]=[],waits:number[]=[];
 const memory=new ParentComponentMemoryV1(parent,0,{ceilingMegabytes:10000,waitMilliseconds:900000,retryWaitMilliseconds:30000,exact:true,authenticated:()=>true,refresh:()=>parent,declare:()=>{},acquire:async(_extra,_signal,recalculate,wait,retry)=>{calls++;if(calls===2)parent=1200;const queued=recalculate!();actual.push(queued);waits.push(retry&&retry.queuedMegabytes===queued&&retry.valid()?retry.waitMilliseconds:wait!);return{reason:"timeout",queuedMegabytes:queued};}});
 expect(await memory.acquire(4000)).toBe(false);expect(await memory.acquire(4000)).toBe(false);expect(actual).toEqual([3000,2800]);expect(waits).toEqual([900000,900000]);
});
