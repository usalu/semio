/** 🪫️ Contract: a slice worker whose process tree stays under half of its granted memory for the declared time gives the surplus back into its own grant (never more often than the declared maximum and never below the floor), keeps running on the same process, and is judged against the smaller grant afterwards; a worker is never started while the host warden holds the machine, and the wait is audible to the client and ends with the hold or the cancellation.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../../🧠️memory/🪫️retention/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {RETENTION_POLICY_V1} from "../../../🧠️memory/🪫️retention/🟨️.mjs";
delete process.env.SEMIO_HOST_CAPACITY;

const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number;leanBasisPoints:number},guard=HOST_POLICY_V1.slicePlanGuard as {reserveMegabytes:number;ceilingBasisPoints:number;settleWaitMilliseconds:number},MiB=1048576;
const wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
type Ask={signal?:AbortSignal;megabytes:number;minimumMegabytes?:number};
type Fake={emit:(event:string,...values:unknown[])=>void;calls:string[]};

const harness=(options:{footprint:number;grant:number;retention?:Record<string,number>|null;held?:()=>string|undefined;withShrink?:boolean}) => {
 const workers:Fake[]=[],asks:Ask[]=[],cuts:number[]=[],claimed:{grantMegabytes?:number;stopped:boolean}[]=[],progress:string[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:20,hostMegabytes:65536,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},hostPressure:()=>"normal",report:()=>undefined,retention:options.retention===undefined?{...RETENTION_POLICY_V1,afterMilliseconds:60}:options.retention,...options.held===undefined?{}:{wardenHold:options.held},
  claims:{claim:(_pid:number,facts:{grantMegabytes?:number;stopped:boolean})=>{claimed.push(facts);},release:()=>undefined},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{asks.push(ask);return{megabytes:options.grant,attach:()=>undefined,grow:async(more:Ask)=>more.megabytes,...options.withShrink===false?{}:{shrink:async(kept:number)=>{cuts.push(kept);return options.grant-kept;}},release:()=>undefined};},
  observe:async()=>options.footprint,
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
 let held:string|undefined="danger";
 const{pool,workers,asks,next}=harness({footprint:600,grant:4096,held:()=>held}),seen:string[]=[],run=pool.run({root:"/tmp/held"},{onProgress:(_ms:number,event:{decision?:{key:string;kind?:string}})=>{if(event.decision?.key==="warden-held")seen.push(String(event.decision.kind));}});
 await wait(250);
 expect(workers).toHaveLength(0);expect(asks).toHaveLength(0);expect(seen.length).toBeGreaterThan(0);expect(seen[0]).toBe("danger");
 held=undefined;
 const first=await next(1);expect(first).toBeDefined();
 first!.emit("message",{type:"done",graph:{}});await run;await pool.close();
});

test("a load that is cancelled while the warden holds the machine ends without ever starting a worker",async()=>{
 const controller=new AbortController(),{pool,workers,asks}=harness({footprint:600,grant:4096,held:()=>"danger"}),run=pool.run({root:"/tmp/held-cancel"},{signal:controller.signal});
 await wait(100);controller.abort(new Error("client gone"));
 await expect(run).rejects.toThrow("client gone");await pool.close();
 expect(workers).toHaveLength(0);expect(asks).toHaveLength(0);
});
