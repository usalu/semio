/** 🧪 A live worker tree is sampled before its first periodic guard tick. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { fileURLToPath } from "node:url";
import { expect, test } from "bun:test";
import { createSlicePoolV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import { observeTreeMegabytesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";

const wait=(milliseconds:number)=>new Promise(resolve=>setTimeout(resolve,milliseconds));
const root=fileURLToPath(new URL(".",import.meta.url));
test("samples a ready physical process tree before a long first tick",async()=>{
 const fixture=fileURLToPath(new URL("./worker-memory-physical-fixture-dec13.py",import.meta.url));
 const child=spawn("repo",["tools","exec","--light","python3","--",fixture],{detached:true,stdio:["ignore","pipe","pipe"]});
 const gone=new Promise<void>(resolve=>child.once("exit",()=>resolve()));
 let output="",grandchild=0,samples=0,tree=0,childRss=0,completed=false;
 child.stdout.on("data",chunk=>{output+=String(chunk);for(const line of output.split(/\r?\n/)){if(/^\d+$/.test(line.trim()))grandchild=Number(line.trim())}});
 for(let n=0;n<200&&!grandchild;n++)await wait(10);
 if(!grandchild){if(child.pid)process.kill(-child.pid,"SIGKILL");await gone;throw new Error("owned fixture did not become ready: "+output)}
 const controller=new AbortController();
 const pool=createSlicePoolV1({
  workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:16384,
  sampleMilliseconds:5000,heartbeatMilliseconds:5000,graceMilliseconds:50,
  unlearnedMegabytes:1,coalesce:{gatherMilliseconds:0,maximumTasks:32},
  elasticity:{unmeasuredMegabytes:256,maximumMegabytes:1024,hostCapBasisPoints:10000,minimumMegabytes:1,leanBasisPoints:10000,measuredBookingBasisPoints:11500},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8192*1048576}),
  hostPressure:()=>"normal",wardenHold:()=>undefined,wardenHolds:()=>false,awaitCalm:async()=>0,
  observe:async(pid:number)=>{samples++;const all=await observeTreeMegabytesV1(pid,undefined,undefined,undefined,undefined,"resident");const own=await observeTreeMegabytesV1(grandchild,undefined,undefined,undefined,undefined,"resident");if(all&&own){tree=all;childRss=own;completed=true}return all},
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:()=>({pid:child.pid,on:(event:string,handler:(...args:any[])=>void)=>child.on(event,handler),send:()=>true,terminate:async()=>{if(child.exitCode===null&&child.signalCode===null&&child.pid)process.kill(-child.pid,"SIGTERM");await gone}}),
  reaper:{reap:async()=>0,killNow:()=>undefined},claims:{claim:()=>undefined,release:()=>undefined},
 });
 const pending=pool.run({root,arguments:["run","cad-editor:build"]},{signal:controller.signal}).catch(()=>undefined);
 try{
  for(let n=0;n<150&&!completed;n++)await wait(10);
  expect(completed).toBe(true);
  expect(samples).toBe(1);
  expect(tree).toBeGreaterThan(childRss);
  expect(childRss).toBeGreaterThan(0);
  expect(tree).toBeLessThan(256);
 }finally{
  controller.abort(new Error("fixture done"));await pending;await pool.close();
  if(child.exitCode===null&&child.signalCode===null&&child.pid)process.kill(-child.pid,"SIGKILL");await gone;
 }
},10000);

test("a pending initial sample blocks duplicate ticks and is ignored after cancellation",async()=>{
 const {EventEmitter}=await import("node:events");
 const worker=Object.assign(new EventEmitter(),{pid:87654321,send:()=>true,terminate:async()=>undefined});
 let calls=0,writes=0,resolveSample!:(amount:number)=>void;
 const observed=new Promise<number>(resolve=>{resolveSample=resolve});
 const controller=new AbortController();
 const pool=createSlicePoolV1({
  workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:16384,sampleMilliseconds:15,heartbeatMilliseconds:5000,graceMilliseconds:50,
  unlearnedMegabytes:1,coalesce:{gatherMilliseconds:0,maximumTasks:32},
  elasticity:{unmeasuredMegabytes:256,maximumMegabytes:1024,hostCapBasisPoints:10000,minimumMegabytes:1,leanBasisPoints:10000,measuredBookingBasisPoints:11500},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8192*1048576}),pressure:()=>({sample:()=>({tripped:false})}),
  hostPressure:()=>"normal",wardenHold:()=>undefined,wardenHolds:()=>false,awaitCalm:async()=>0,
  observe:()=>{calls++;return observed},
  learned:{read:()=>0,write:()=>{writes++}},
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:()=>worker,reaper:{reap:async()=>0,killNow:()=>undefined},claims:{claim:()=>undefined,release:()=>undefined},
 });
 const pending=pool.run({root,arguments:["run","cad-editor:build"]},{signal:controller.signal}).catch(()=>undefined);
 try{
  for(let n=0;n<100&&calls===0;n++)await wait(5);
  expect(calls).toBe(1);await wait(80);expect(calls).toBe(1);
  controller.abort(new Error("fixture done"));await pending;
  resolveSample(500);await wait(30);
  expect(calls).toBe(1);expect(writes).toBe(0);
 }finally{controller.abort();resolveSample(500);await pending;await pool.close()}
},10000);

test("a real over-grant tree is stopped on the immediate sample",async()=>{
 const fixture=fileURLToPath(new URL("./worker-memory-physical-fixture-dec13.py",import.meta.url));
 const child=spawn("repo",["tools","exec","--light","python3","--",fixture],{detached:true,stdio:["ignore","pipe","pipe"]});
 const gone=new Promise<void>(resolve=>child.once("exit",()=>resolve()));
 let output="",grandchild=0,samples=0,tree=0,childRss=0,completed=false,terminated=false;
 child.stdout.on("data",chunk=>{output+=String(chunk);for(const line of output.split(/\r?\n/)){if(/^\d+$/.test(line.trim()))grandchild=Number(line.trim())}});
 for(let n=0;n<200&&!grandchild;n++)await wait(10);
 if(!grandchild){if(child.pid)process.kill(-child.pid,"SIGKILL");await gone;throw new Error("owned fixture did not become ready: "+output)}
 const controller=new AbortController();
 const pool=createSlicePoolV1({
  workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:16384,
  sampleMilliseconds:5000,heartbeatMilliseconds:5000,graceMilliseconds:50,
  unlearnedMegabytes:1,coalesce:{gatherMilliseconds:0,maximumTasks:32},
  elasticity:{unmeasuredMegabytes:8,maximumMegabytes:1024,hostCapBasisPoints:10000,minimumMegabytes:1,leanBasisPoints:10000,measuredBookingBasisPoints:11500},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8192*1048576}),
  hostPressure:()=>"normal",wardenHold:()=>undefined,wardenHolds:()=>false,awaitCalm:async()=>0,
  observe:async(pid:number)=>{samples++;const all=await observeTreeMegabytesV1(pid,undefined,undefined,undefined,undefined,"resident");const own=await observeTreeMegabytesV1(grandchild,undefined,undefined,undefined,undefined,"resident");if(all&&own){tree=all;childRss=own;completed=true}return all},
  growth:{maximum:0,overGrantBasisPoints:11500},
  reserve:async()=>({megabytes:8,grow:async()=>0,attach:()=>undefined,release:()=>undefined}),
  createWorker:()=>({pid:child.pid,on:(event:string,handler:(...args:any[])=>void)=>child.on(event,handler),send:()=>true,terminate:async()=>{terminated=true;controller.abort(new Error("verified over-grant"));if(child.exitCode===null&&child.signalCode===null&&child.pid)process.kill(-child.pid,"SIGTERM");await gone}}),
  reaper:{reap:async()=>0,killNow:()=>undefined},claims:{claim:()=>undefined,release:()=>undefined},
 });
 const pending=pool.run({root,arguments:["run","cad-editor:build"]},{signal:controller.signal}).catch(()=>undefined);
 try{
  for(let n=0;n<150&&!terminated;n++)await wait(10);
  expect(completed).toBe(true);expect(terminated).toBe(true);console.log(JSON.stringify({tree,childRss,syntheticGrant:8,samples}));
  expect(samples).toBe(1);
  expect(tree).toBeGreaterThan(childRss);
  expect(childRss).toBeGreaterThan(0);
  expect(tree).toBeLessThan(256);
 }finally{
  controller.abort(new Error("fixture done"));await pending;await pool.close();
  if(child.exitCode===null&&child.signalCode===null&&child.pid)process.kill(-child.pid,"SIGKILL");await gone;
 }
},10000);
