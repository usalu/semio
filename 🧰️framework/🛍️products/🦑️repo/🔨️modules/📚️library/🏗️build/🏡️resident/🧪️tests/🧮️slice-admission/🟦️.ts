/** 🧮️ Contract: a slice read starts beside the running ones when its own need fits the memory the host can give them, not when a count by the largest peak of any scope says so, so a small read (one project) is never queued behind a large one (the whole closure) for the minutes the large one takes. Admission and the cap on concurrent reads equal an independent Python oracle on language-agnostic JSON vectors; the pool admits a small read beside a large one and still queues a read that does not fit, and a pool without the rule keeps its count.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs (`sliceAdmitsV1`, `sliceWorkerCapV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {sliceAdmitsV1,sliceConcurrencyV1,sliceWorkerCapV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import fixture from "./🧫️fixtures/🔣️.json";

type Admit={name:string;host:number;floor:number;available?:number;held?:number;running:number[];need:number;maximum:number};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {admits:boolean[];caps:number[]};})();
const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number};
const until=async(check:()=>boolean)=>{for(let wait=0;!check()&&wait<300;wait++)await new Promise(done=>setTimeout(done,10));expect(check()).toBe(true);};

test("slice read admission equals the independent Python oracle",()=>{
 (fixture.admits as Admit[]).forEach((row,index)=>{
  const answer=sliceAdmitsV1({hostMegabytes:row.host,floorMegabytes:row.floor,...row.available===undefined?{}:{availableMegabytes:row.available},heldMegabytes:row.held??0,runningMegabytes:row.running.reduce((sum,each)=>sum+each,0),runningLoads:row.running.length,needMegabytes:row.need,maximum:row.maximum});
  expect(answer,row.name).toBe(expected.admits[index]!);
 });
 expect(expected.admits.some(Boolean)&&expected.admits.some(answer=>!answer)).toBe(true);
});

test("the cap on concurrent reads equals the oracle",()=>{
 fixture.caps.forEach((row,index)=>expect(sliceWorkerCapV1({hostMegabytes:row.host,cores:row.cores}),row.name).toBe(expected.caps[index]!));
});

test("a read of the size of the largest running one is admitted exactly as the count by the largest peak admits it",()=>{
 for(const [host,peak,running] of [[16384,5000,1],[16384,5000,2],[16384,8234,1],[65536,6000,3]] as const){
  const counted=sliceConcurrencyV1({hostMegabytes:host,floorMegabytes:2048,peakMegabytes:peak,unlearnedMegabytes:2048,minimumMegabytes:2048,maximum:8,largestMegabytes:peak,heldMegabytes:0});
  expect(sliceAdmitsV1({hostMegabytes:host,floorMegabytes:2048,runningMegabytes:running*peak,runningLoads:running,needMegabytes:peak,maximum:8}),`${host} MB, ${running} running of ${peak} MB`).toBe(running<counted);
 }
});

const poolOf=(options:Record<string,unknown>,peaks:Record<string,number>)=>{
 const started:string[]=[],finish=new Map<string,()=>void>();
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),heartbeatMilliseconds:20,graceMilliseconds:50,sampleMilliseconds:20,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  learned:{read:(scope?:string)=>peaks[String(scope)]??0,write:()=>undefined},wardenHold:()=>undefined,reaper:{reap:async()=>0,killNow:()=>undefined},
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),
  createWorker:(_url:URL,data:{name?:unknown})=>{const name=String(data.name);const listeners:Record<string,(value:unknown)=>void>={};started.push(name);finish.set(name,()=>listeners.message?.({type:"done",graph:{}}));return{pid:undefined,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},terminate:async()=>0};},...options} as never);
 const ask=(name:string)=>pool.run({root:"/tmp/"+name,name,arguments:[name]} as never);
 return {pool,started,finish,ask};
};
const admits=(maximum:number)=>(state:{runningLoads:number;runningMegabytes:number;heldMegabytes:number;needMegabytes:number})=>sliceAdmitsV1({...state,hostMegabytes:16384,floorMegabytes:2048,maximum});

test("the pool starts a small read beside a large one and queues the reads that no longer fit, each when its own need fits",async()=>{
 const peaks={"/tmp/big":6000,"/tmp/big2":6000,"/tmp/big3":6000,"/tmp/small":300},{pool,started,finish,ask}=poolOf({maximum:()=>4,admits:admits(4)},peaks);
 const runs=[ask("big")];
 await until(()=>started.length===1);
 runs.push(ask("small"));
 await until(()=>started.length===2);
 runs.push(ask("big2"),ask("big3"));
 await until(()=>pool.stats().queued===2);
 await new Promise(done=>setTimeout(done,80));
 expect(started,"two large reads and a small one do not fit the host").toEqual(["big","small"]);
 finish.get("small")!();
 await until(()=>started.length===3);
 expect(started[2],"two large reads fit beside each other").toBe("big2");
 expect(pool.stats().queued).toBe(1);
 finish.get("big")!();
 await until(()=>started.length===4);
 expect(started[3]).toBe("big3");
 for(const name of ["big2","big3"]){await until(()=>finish.has(name));finish.get(name)!();}
 await Promise.all(runs);await pool.close();
});

test("a pool without the rule keeps its count: the small read waits for the large one",async()=>{
 const peaks={"/tmp/big":6000,"/tmp/small":300},{pool,started,finish,ask}=poolOf({maximum:1},peaks);
 const runs=[ask("big")];
 await until(()=>started.length===1);
 runs.push(ask("small"));
 await until(()=>pool.stats().queued===1);
 await new Promise(done=>setTimeout(done,80));
 expect(started).toEqual(["big"]);
 finish.get("big")!();
 await until(()=>started.length===2);
 finish.get("small")!();
 await Promise.all(runs);await pool.close();
});
