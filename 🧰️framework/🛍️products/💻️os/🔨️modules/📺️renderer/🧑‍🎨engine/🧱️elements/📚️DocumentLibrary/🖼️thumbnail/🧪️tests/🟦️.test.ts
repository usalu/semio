import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {createThumbnailKeeperV1} from "../🟦️.ts";

const source = new TextEncoder().encode('<svg viewBox="0 0 2 2"/>');

const flush = () => new Promise(resolve => setTimeout(resolve,0));

test("coalesces repeated saves of the same revision within its active keeps",async()=>{
 const db=new Database(":memory:");
 try {
  const attempts=db.query("select count(distinct value) as n from json_each(?1)");
  for(const entry of cases){
   const expected=(attempts.get(JSON.stringify(entry.savedOwners)) as {n:number}).n;
   expect(expected).toBe(entry.expectedAttempts);
   let due:(()=>void)|undefined;
   let release:((value:Uint8Array)=>void)|undefined;
   const pending=new Promise<Uint8Array>(resolve=>{release=resolve;});
   let calls=0, keeps=0, scheduled=0;
   const keeper=createThumbnailKeeperV1({
    picture:()=>++calls===1?pending:Promise.resolve(source),
    paint:async()=>source,
    keep:async()=>{keeps++;},
    schedule:job=>{scheduled++;due=job;return()=>{if(due===job)due=undefined;};},
    report:error=>{throw error;},
   });
   keeper.saved("remodel-document",7);
   keeper.saved("remodel-document",7);
   expect(scheduled).toBe(1);
   const first=due;
   due=undefined;
   first?.();
   if(entry.savedOwners[0]!==entry.savedOwners[1])keeper.cancel();
   keeper.saved("remodel-document",7);
   release?.(source);
   await flush();
   const next=due as (()=>void)|undefined;
   due=undefined;
   next?.();
   await flush();
   expect(calls).toBe(expected);
   expect(keeps).toBe(1);
  }
 }finally{db.close();}
});
