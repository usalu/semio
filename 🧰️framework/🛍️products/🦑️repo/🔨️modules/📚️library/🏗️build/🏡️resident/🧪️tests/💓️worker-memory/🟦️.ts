/** 💓️ Contract: the memory rows of a slice pool name what its workers held, the running worker first, then the most recent finished ones, at most as many as the pool admits at once, also when that bound is the function of the host the service passes (a pool that sliced by the function itself reported no worker at all, so the service's status and exit rows never showed a worker's heap).
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs `memory`
 * @see ./🐍️.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{EventEmitter}from"node:events";
import{fileURLToPath}from"node:url";
import fixture from"./🔣️.json" with{type:"json"};
import{createSlicePoolV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";

type RowV1={index:number;running:boolean;heapMb:number;extraMb:number;objectCount:number;objectTypes:unknown[];ageMilliseconds?:number};
const oracle=JSON.parse(spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"}).stdout) as Record<"finished"|"running"|"after",RowV1[]>;
const shown=(rows:readonly RowV1[])=>rows.map(({ageMilliseconds,...row})=>{expect(ageMilliseconds).toBeGreaterThanOrEqual(0);return row;});

test("the pool reports the memory of its running and recent workers under a host-sized worker bound",async()=>{
 const workers:EventEmitter[]=[],next=async()=>{while(workers.length===0)await new Promise(resolve=>setTimeout(resolve,5));return workers.shift()!;};
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused"),maximum:()=>fixture.maximum,hostMegabytes:8192,pressure:()=>({sample:()=>({tripped:false})}),reaper:{reap:async()=>0,killNow:()=>undefined},createWorker:()=>{const worker=Object.assign(new EventEmitter(),{terminate:async()=>undefined});workers.push(worker);return worker;}} as never);
 try{
  for(const[position,sample]of fixture.finished.entries()){const load=pool.run({root:"/memory-"+position}),worker=await next();worker.emit("message",{type:"memory",...sample});worker.emit("message",{type:"done",graph:{}});await load;}
  expect(shown(pool.memory())).toEqual(oracle.finished);
  const load=pool.run({root:"/memory-running"}),worker=await next();worker.emit("message",{type:"memory",...fixture.running});
  expect(shown(pool.memory())).toEqual(oracle.running);
  worker.emit("message",{type:"done",graph:{}});await load;
  expect(shown(pool.memory())).toEqual(oracle.after);
 }finally{await pool.close();}
});
