/** 💽️ Contract: a stage that its supervisor stopped does not start again on a disk that is too small for what it had already written; a success forgets the lesson; the worker stays ready meanwhile and says why it waits, in English and German. The numbers equal the vectors and an independent Python model.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {CAS_RESERVE_FACTOR_V1} from "../../../../../🗄️cas/🧬️schema/🟦️.ts";
import {READY_POLICY_V1 as P,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyDiskNeedV1,readyDiskRefusalV1,readyDiskShortV1,readyRefreshingPatchV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStatusV1,type ReadyTimingV1} from "../../🟦️.ts";
import {readyStoppedNeedV1,type ReadyStoppedRunV1} from "../🟦️.ts";

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=join(import.meta.dir,".."),MB=1048576,total=233752*MB;
const run=(outcome:ReadyTimingV1["outcome"],growthMegabytes:number|null,reason?:string):ReadyTimingV1=>({stage:"dependencies",startedMs:1,endedMs:2,seconds:1,exit:0,outcome,peakMegabytes:1,attempts:0,digest:"d",growthMegabytes,...reason===undefined?{}:{stopBy:{supervisor:1,reason,atMs:2}}});
const facts=(free:number)=>()=>({freeBytes:free*MB,freeInodes:null,totalBytes:total});
const stopped=[run("ok",11),run("ok",34),run("ok",null),run("interrupted",3747,"cancel")];

test("every case equals the vectors and the Python model, and Ajv accepts its runs",()=>{
 const model=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"}),valid=new Ajv({strict:false}).compile(schema.definitions.Run);
 expect(model.status,model.stderr).toBe(0);
 const numbers=JSON.parse(model.stdout) as unknown[];
 expect(vectors.factor).toBe(CAS_RESERVE_FACTOR_V1);
 vectors.cases.forEach((row,index)=>{
  const got=readyStoppedNeedV1(row.stage,row.runs as readonly ReadyStoppedRunV1[],vectors.factor,row.floor);
  expect<unknown>(got,row.name).toBe(row.expected);
  expect<unknown>(got,row.name).toBe(numbers[index]);
  for(const item of row.runs)expect(valid(item),row.name).toBe(true);
 });
});

test("a stage stopped by the disk guard is not started again before its own growth fits, and starts when it does",()=>{
 expect(readyDiskNeedV1("dependencies",stopped,total)).toMatchObject({megabytes:7494,source:"measured"});
 const input={stage:"dependencies",paths:["/w/.cache"],runs:stopped};
 for(const free of[2400,4466,7493])expect(readyDiskShortV1({...input,facts:facts(free)}),String(free)).toEqual({path:"/w/.cache",resource:"space",needed:7494,available:free});
 expect(readyDiskShortV1({...input,facts:facts(7494)})).toBeNull();
 expect(readyDiskShortV1({...input,runs:[...stopped,run("ok",12)],facts:facts(4466)})).toBeNull();
});

test("the lesson never asks for more than the ceilings of the policy and never lowers a declared need",()=>{
 expect(readyDiskNeedV1("dependencies",[run("ok",10),run("interrupted",15_600,"cancel")],total).megabytes).toBe(P.diskGrowth.measuredCeilingMegabytes);
 expect(readyDiskNeedV1("dependencies",[run("ok",10),run("interrupted",9_000,"cancel")],20_000*MB).megabytes).toBe(5000);
 expect(readyDiskNeedV1("dependencies",[run("interrupted",500,"cancel")],total)).toMatchObject({megabytes:P.diskRequirements.dependencies.megabytes,source:"declared"});
});

test("a worker whose refresh waits for disk space stays ready and names path, need and free space in both languages",()=>{
 const refusal=readyDiskRefusalV1("dependencies",{path:"/w/.cache",resource:"space",needed:7494,available:4466}),patch=readyRefreshingPatchV1({state:"waiting",ready:false,stage:"dependencies",refusal},"dependencies");
 expect([patch.state,patch.ready,patch.refreshing]).toEqual(["ready",true,true]);
 for(const text of[patch.refusal?.en,patch.refusal?.de])for(const part of["/w/.cache","7494","4466"])expect(text).toContain(part);
 expect(readyRefreshingPatchV1({state:"waiting",ready:false,stage:"dependencies",refusal:{code:"memory-low"} as never},"dependencies").refusal).toBeNull();
});

/** 🌍️ A worker whose dependency lock changed, on a volume whose free space the test sets before each look: `ready` says whether it had been ready before. */
function world(ready:boolean,free:(look:number)=>number,looks:number){
 const digest=(lock:string)=>readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?lock.repeat(64):"b".repeat(64)}),before=digest("a"),after=digest("c"),directory=mkdtempSync(join(tmpdir(),"ready-put-off-"));scratch.push(directory);
 let state:ReadyLocalStateV1=ready?{...emptyReadyStateV1(),readyMs:5,stages:Object.fromEntries(before.stages.map(row=>[row.name,{digest:row.digest,doneMs:999_999}]))}:emptyReadyStateV1(),marker=ready,now=1_000_000,look=0;
 const controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[],said:string[]=[],calls:string[]=[],cleaned:string[]=[];
 const ports:ReadyPortsV1={server:false,now:()=>now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{now+=milliseconds;await new Promise<void>(done=>setTimeout(done,1));if(++look>=looks||signal.aborted)controller.abort();},
  digests:async()=>after,state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},marker:{exists:()=>marker,write:()=>{marker=true;}},repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  disk:name=>name==="dependencies"?readyDiskShortV1({stage:name,paths:["/w/.cache"],facts:facts(free(look)),runs:stopped}):null,
  recover:async()=>{cleaned.push("recover");return{fits:false,consumers:[]};},heal:async()=>{cleaned.push("heal");return{grown:0,unfit:null};},
  run:async row=>{calls.push(row.name);return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:512,tail:[]} as ReadyRunResultV1;},
  status:{update:patch=>{updates.push(patch);}},say:line=>{said.push(line);}};
 return{ports,controller,updates,said,calls,cleaned};
}

test("a ready worker without room puts its refresh off: it stays ready, starts no clean-up, says it once in both languages, and refreshes when there is room",async()=>{
 const w=world(true,look=>look<3?4466:9000,6);
 await runReadyV1(w.ports,w.controller.signal);
 const waiting=w.updates.filter(update=>update.refusal?.code==="disk-short");
 expect(waiting).toHaveLength(3);
 for(const update of waiting)expect([update.state,update.ready,update.refreshing]).toEqual(["ready",true,true]);
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.cleaned.includes("recover")).toBe(false);
 expect(w.said.filter(line=>line.includes("7494")&&line.includes(" / "))).toHaveLength(1);
 expect(w.calls).toContain("dependencies");
});

test("no clean-up and no repair begins while the refresh is put off, and a worker that is not ready keeps the way it had",async()=>{
 const off=world(true,()=>4466,4);
 await runReadyV1(off.ports,off.controller.signal);
 expect(off.cleaned).toEqual([]);expect(off.calls).toEqual([]);
 const first=world(false,()=>4466,4);
 await runReadyV1(first.ports,first.controller.signal);
 expect(first.cleaned).toContain("recover");expect(first.updates.some(update=>update.ready===false&&update.refusal?.code==="disk-unfit")).toBe(true);
});
