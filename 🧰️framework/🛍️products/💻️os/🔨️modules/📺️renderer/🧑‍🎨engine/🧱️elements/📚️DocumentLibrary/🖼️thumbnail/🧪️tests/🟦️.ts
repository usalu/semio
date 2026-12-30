import {expect,test} from "bun:test";
import {createThumbnailKeeperV1} from "../🟦️.ts";

test("a refused stale picture does not suppress the newer saved revision",async()=>{
 let scheduled:(()=>void)|undefined,resolveFirst!:(source:Uint8Array)=>void;
 const picture=new TextEncoder().encode('<svg viewBox="0 0 2 2"></svg>'),seen:number[]=[],kept:number[]=[];
 let revision=0;
 const keeper=createThumbnailKeeperV1({
  picture:async(_id,_signal,current)=>{revision=current;seen.push(current);return current===1?new Promise<Uint8Array>(resolve=>{resolveFirst=resolve;}):picture;},
  paint:async()=>new Uint8Array([1]),
  keep:async()=>{kept.push(revision);return revision!==1;},
  schedule:run=>{scheduled=run;return ()=>{scheduled=undefined;};},
  report:error=>{throw error;},
 });
 keeper.saved("doc",1);scheduled!();
 keeper.saved("doc",2);resolveFirst(picture);
 for(let i=0;i<20;i++)await Promise.resolve();
 expect(kept).toEqual([]);expect(scheduled).toBeDefined();
 scheduled!();for(let i=0;i<20;i++)await Promise.resolve();
 expect(seen).toEqual([1,2]);expect(kept).toEqual([2]);
});

import { guardedPictureV1 } from "../🟦️.ts";

test("a moving or cancelled revision never returns a live picture",async()=>{
 let current=true, calls=0, finish!:(value:Uint8Array)=>void;
 const controller=new AbortController(), picture=new Uint8Array([7]);
 expect(await guardedPictureV1(()=>false,async()=>{calls++;return picture;},controller.signal)).toBeNull();
 expect(calls).toBe(0);
 const pending=guardedPictureV1(()=>current,()=>new Promise(resolve=>{finish=resolve;}),controller.signal);
 current=false;finish(picture);expect(await pending).toBeNull();
 current=true;const cancelled=guardedPictureV1(()=>current,()=>new Promise(resolve=>{finish=resolve;}),controller.signal);
 controller.abort();finish(picture);expect(await cancelled).toBeNull();
 expect(await guardedPictureV1(()=>true,async()=>picture,new AbortController().signal)).toEqual(picture);
});

test("revision guard follows the neutral cases",async()=>{
 const cases=await import("./🧫️fixtures/revision-guard.json",{with:{type:"json"}}).then(value=>value.default);
 for(const row of cases){
  let current=row.before;const controller=new AbortController();
  const actual=await guardedPictureV1(()=>current,async()=>{current=row.after;if(row.aborted)controller.abort();return new Uint8Array([1]);},controller.signal);
  expect(actual!==null).toBe(row.accepted);
 }
});
