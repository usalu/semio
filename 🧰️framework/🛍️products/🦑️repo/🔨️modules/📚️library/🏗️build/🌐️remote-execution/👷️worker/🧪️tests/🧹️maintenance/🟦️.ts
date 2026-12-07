import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createWorkerMaintenanceV1} from "../../🧹️maintenance/🟦️.ts";
import fixture from "./🔣️.json";

test("the maintenance pass coalesces triggers through a slow walk and starts its cooldown when it settles",async()=>{
 let now=0;
 const owner=new AbortController(),retiring=Promise.withResolvers<void>(),released=Promise.withResolvers<void>(),operations:string[]=[];
 const maintenance=createWorkerMaintenanceV1({intervalMilliseconds:fixture.intervalMilliseconds,signal:owner.signal,now:()=>now,
  retire:async()=>{operations.push("retire");retiring.resolve();await released.promise;},
  prune:async()=>{operations.push("prune");},
 });
 const active=maintenance.tick();
 try{
  await retiring.promise;
  for(const time of fixture.blockedTouches){
   now=time;
   expect(maintenance.tick()).toBe(active);
  }
  expect(operations).toEqual(["retire"]);
  released.resolve();
  await active;
  const settledAt=now;
  for(const time of fixture.afterRelease){now=time;await maintenance.tick();}
  expect(operations).toEqual(fixture.expected);
  const sql=new Database(":memory:");
  try{
   const next=sql.query("SELECT min(value) FROM json_each(?) WHERE value >= ?").values(JSON.stringify(fixture.afterRelease),settledAt+fixture.intervalMilliseconds)[0]?.[0];
   expect(next).toBe(now);
  }finally{sql.close();}
 }finally{released.resolve();await maintenance.stop();}
});

test("stopping maintenance cancels the active walk and waits for it before releasing ownership",async()=>{
 const owner=new AbortController(),pruning=Promise.withResolvers<void>(),cancelled=Promise.withResolvers<void>(),released=Promise.withResolvers<void>();
 let starts=0;
 const maintenance=createWorkerMaintenanceV1({intervalMilliseconds:fixture.intervalMilliseconds,signal:owner.signal,
  retire:async()=>{},
  prune:async signal=>{
   starts++;
   signal.addEventListener("abort",()=>cancelled.resolve(),{once:true});
   pruning.resolve();
   await released.promise;
  },
 });
 void maintenance.tick();
 try{
  await pruning.promise;
  let stopped=false;
  const ending=maintenance.stop().then(()=>{stopped=true;});
  await cancelled.promise;
  expect(stopped).toBe(false);
  released.resolve();
  await ending;
  await maintenance.tick();
  expect(starts).toBe(1);
 }finally{released.resolve();await maintenance.stop();}
});
