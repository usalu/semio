/** 🪤️ Contract: a slice worker that the pool stopped itself while it waits for host capacity is never left stopped once the wait cannot help it: it is continued when its footprint falls back under its grant, when the denial cooldown ends or the growth wait expires (even for a gate that ignores its abort signal), and before it is ended, because a stopped process never receives a termination signal. The cases are a language-agnostic JSON fixture.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ./🧫️cases.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import fixture from "./🧫️cases.json";

delete process.env.SEMIO_HOST_CAPACITY;
const MiB=1048576,wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const elasticity=HOST_POLICY_V1.sliceHostElasticity,guard=HOST_POLICY_V1.slicePlanGuard as {reserveMegabytes:number;ceilingBasisPoints:number;settleWaitMilliseconds:number},base=HOST_POLICY_V1.sliceGrantGrowth;

for(const row of fixture.cases)test(row.name,async()=>{
 let footprint=row.footprints.first;const calls:string[]=[],released:number[]=[];let fake:{emit:(event:string,...values:unknown[])=>void}|undefined;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:65536,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},wardenHold:()=>undefined,awaitCalm:async()=>0,reaper:{reap:async()=>0,killNow:()=>undefined},hostPressure:()=>"normal",report:()=>undefined,growth:{...base,...row.growth},
  claims:{claim:()=>undefined,release:()=>undefined},headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:{megabytes:number})=>({megabytes:fixture.grantMegabytes,attach:()=>undefined,grow:(_more:unknown)=>row.gate==="deny"?Promise.reject(new Error("denied")):new Promise<number>(()=>undefined),release:()=>{released.push(1);}}),
  observe:async()=>footprint,
  createWorker:()=>{const listeners:Record<string,(...values:unknown[])=>void>={};fake={emit:(event,...values)=>listeners[event]?.(...values)};
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake!.emit("message",{type:"settled"}));return true;},suspend:()=>{calls.push("suspend");},resume:()=>{calls.push("resume");},terminate:async()=>{calls.push("terminate");return 0;}};}});
 const controller=new AbortController(),run=pool.run({root:"/tmp/parked"},{signal:controller.signal}).then(()=>"done",()=>"ended");
 const settled=async(count:number)=>{for(let tries=0;calls.length<count&&tries<300;tries++)await wait(10);};
 await settled(Math.min(row.expectCalls.length,3));
 footprint=row.footprints.after;
 if(row.then==="cancel")controller.abort(new Error("cancelled"));
 await settled(row.expectCalls.length);
 expect(calls.slice(0,row.expectCalls.length)).toEqual(row.expectCalls);
 if(row.then==="cancel")expect(await run).toBe("ended");else{fake!.emit("message",{type:"done",graph:{}});expect(await run).toBe("done");}
 await pool.close();
 expect(released.length>0).toBe(row.released);
 const db=new Database(":memory:");
 try{
  const free=db.query("select case when ?1*10000<=?2*?3 then 1 else 0 end as free").get(row.footprints.after,fixture.grantMegabytes,fixture.overGrantBasisPoints)as{free:number};
  expect(free.free===1).toBe(row.footprints.after<=fixture.grantMegabytes*fixture.overGrantBasisPoints/10000);
 }finally{db.close();}
});
