import {readBacklogPlanV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts";
import {readEventSpansV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {readNativeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {WATCH_POLICY_V1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts";
import {deepEqual,ok} from "node:assert/strict";

const [store,executable]=process.argv.slice(2) as [string,string];
for(let run=0;run<3;run++){
 const planStarted=performance.now(),{behind,ranges}=await readBacklogPlanV1(store,AbortSignal.timeout(15000));
 const planMs=Math.round(performance.now()-planStarted);
 const time=async(operation:()=>Promise<string[]>)=>{
  const start=performance.now(),paths=await operation();
  return {paths,ms:Math.round(performance.now()-start)};
 };
 const oracle=()=>time(async()=>{
  const tail:string[]=[],signal=AbortSignal.timeout(15000);
  for(const {origin,start,head} of ranges){
   const remaining=WATCH_POLICY_V1.backlog.tailEvents-tail.length;
   if(remaining<=0)break;
   for(const event of (await readEventSpansV1(store,origin,start,undefined,head,remaining,signal)).events)tail.push(event.path);
  }
  return tail;
 });
 const native=()=>time(async()=>{
  const tail:string[]=[],input=JSON.stringify({ranges:ranges.map(({origin,start,head})=>({origin,start,head:{segment:head.segment,bytes:head.bytes}}))});
  const complete=await readNativeFleetV1<{type:"paths";paths:readonly string[]}|{type:"error";message:string}>(
   {executable,section:"replica-tail",store,nowMs:Date.now(),input,signal:AbortSignal.timeout(15000)},row=>{
    if(row.type==="paths")tail.push(...row.paths);else throw new Error(row.message);
   });
  ok(complete,"native receipt was incomplete");
  return tail;
 });
 const readings=run%2===0?[await oracle(),await native()]:[await native(),await oracle()].reverse();
 const [expected,found]=readings as [Awaited<ReturnType<typeof oracle>>,Awaited<ReturnType<typeof native>>];
 deepEqual(found.paths,expected.paths);
 console.log(JSON.stringify({planMs,origins:behind.length,paths:found.paths.length,oracleMs:expected.ms,nativeMs:found.ms}));
}
