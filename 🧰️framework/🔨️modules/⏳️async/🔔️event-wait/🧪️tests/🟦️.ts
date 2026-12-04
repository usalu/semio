import {expect,test} from "bun:test";
import {setTimeout as systemSleep} from "node:timers/promises";
import {sleepUnlessAborted} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type RowV1=(typeof fixture.rows)[number];

/** 👂️ An abort controller whose signal counts the abort listeners registered on it now. */
const countedController=():{controller:AbortController;listening:()=>number}=>{
 const controller=new AbortController(),signal=controller.signal,live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions|boolean)=>{if(type==="abort")live.add(listener);add(type,listener,options);}) as typeof signal.addEventListener;
 signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions|boolean)=>{if(type==="abort")live.delete(listener);remove(type,listener,options);}) as typeof signal.removeEventListener;
 signal.addEventListener("abort",()=>{live.clear();},{once:true});
 return {controller,listening:()=>live.size-(controller.signal.aborted?0:1)};
};

/** 🏃️ Plays one row and answers what ended its last sleep and how many listeners are left. */
async function play(row:RowV1):Promise<{endedBy:string;listenersLeft:number}>{
 const {controller,listening}=countedController();
 if(row.aborted)controller.abort();
 let endedBy="timer";
 for(let turn=0;turn<row.turns;turn++){
  let woken=false,aborted=false;
  const abortTimer=row.abortAfterMilliseconds===null||turn<row.turns-1?undefined:setTimeout(()=>{aborted=true;controller.abort();},row.abortAfterMilliseconds);
  await sleepUnlessAborted(row.milliseconds??Infinity,controller.signal,wake=>{if(row.wakeAfterMilliseconds!==null)setTimeout(()=>{woken=true;wake();},row.wakeAfterMilliseconds);});
  if(abortTimer!==undefined)clearTimeout(abortTimer);
  endedBy=woken?"wake":aborted||controller.signal.aborted?"abort":"timer";
 }
 return {endedBy,listenersLeft:listening()};
}

for(const row of fixture.rows)test(row.name,async()=>{
 expect(await play(row)).toEqual(row.expected);
});

test("the system timer of the runtime (node:timers/promises) ends the same rows by the same cause, rejecting where this sleep resolves",async()=>{
 for(const row of fixture.rows.filter(row=>row.wakeAfterMilliseconds===null&&row.turns===1)){
  const controller=new AbortController();
  if(row.aborted)controller.abort();
  const abortTimer=row.abortAfterMilliseconds===null?undefined:setTimeout(()=>{controller.abort();},row.abortAfterMilliseconds);
  const endedBy=await systemSleep(row.milliseconds??60000,undefined,{signal:controller.signal}).then(()=>"timer",()=>"abort");
  if(abortTimer!==undefined)clearTimeout(abortTimer);
  expect(endedBy).toBe(row.expected.endedBy);
 }
});
