import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {orderHostWaitersV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {ParentComponentMemoryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts";
import row from "./growth-retry-age.json";

test("the published queue arrival determines the relative place of equal-class growth",()=>{
  const waiter=(id:string,arrival:number)=>({request:{id,operation:"cargo-growth",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:row.extraMegabytes,cpuPerJob:1},pid:1,startMs:row.queuedSinceMs,arrivedAtMs:arrival});
  const later=waiter("later-growth",row.laterSinceMs),retry=waiter("retry-growth",row.retryAtMs);
  const order=(candidate:typeof retry)=>orderHostWaitersV1([later,candidate]).map(item=>item.request.id);
  expect(order(retry)).toEqual(["later-growth","retry-growth"]);
  const preserved={...retry,arrivedAtMs:row.queuedSinceMs};
  expect(order(preserved)).toEqual(["retry-growth","later-growth"]);
  const interactive={...later,request:{...later.request,id:"interactive",priority:"interactive" as const}};
  expect(orderHostWaitersV1([preserved,interactive]).map(item=>item.request.id)).toEqual(["interactive","retry-growth"]);
  const db=new Database(":memory:");
  try{
    db.run("create table queue (id text, arrival integer)");
    db.run("insert into queue values (?, ?), (?, ?)",[later.request.id,later.arrivedAtMs,preserved.request.id,preserved.arrivedAtMs]);
    expect(db.query("select id from queue order by arrival, id").all().map((item:any)=>item.id)).toEqual(order(preserved));
  }finally{db.close();}
});

test("component retry carries the queue time only for the same authenticated requirement",async()=>{
  const retries: unknown[]=[];
  let authorized=true;
  const growth={ceilingMegabytes:10000,waitMilliseconds:100,retryWaitMilliseconds:50,refresh:()=>100,declare:()=>{},exact:true,authenticated:()=>authorized,
    acquire:async(extra:number,_signal:unknown,_recalculate:unknown,_wait:unknown,retry:unknown)=>{retries.push(retry);return {reason:"timeout" as const,queuedMegabytes:extra,queuedSinceMs:row.queuedSinceMs};}};
  const memory=new ParentComponentMemoryV1(100,0,growth);
  expect(await memory.acquire(1100)).toBe(false);
  expect(await memory.acquire(1100)).toBe(false);
  expect(retries[0]).toBeUndefined();
  expect(retries[1]).toMatchObject({queuedMegabytes:1000,queuedSinceMs:row.queuedSinceMs});
  expect(await memory.acquire(1200)).toBe(false);
  expect(retries[2]).toBeUndefined();
  authorized=false;
  expect(await memory.acquire(1200)).toBe(false);
  expect(retries[3]).toBeUndefined();
});
