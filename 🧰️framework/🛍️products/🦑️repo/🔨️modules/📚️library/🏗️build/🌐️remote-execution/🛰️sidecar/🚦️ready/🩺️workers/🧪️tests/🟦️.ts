import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawn} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {collectReadyWorkersV1,readReadyWorkersAsyncV1,readNamedReadyWorkerV1,namedWorkerReceiptV1,READY_OFFLINE_SECONDS_V1,readReadyWorkersV1,readyRecentRunsV1,type ReadyWorkerRowV1} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import workerVectors from "./🔣️.json" with {type:"json"};
import namedSequence from "./named-sequence.json" with {type:"json"};
import fleetSchema from "../../../../../🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import Ajv from "ajv";

/** 🩺️ Contract: the fleet store says what each worker really is: a machine without any sign of life is offline whatever its last record claims, an origin that never wrote a record is absent. */
const P=schema.definitions.Policy.const,now=workerVectors.nowMs;
const origin=(store:string,name:string,files:Readonly<Record<string,{content:unknown;ageMs:number}>>):void=>{
 const directory=join(store,"v1","origins",name);mkdirSync(directory,{recursive:true});
 for(const [file,{content,ageMs}] of Object.entries(files)){const path=join(directory,file);writeFileSync(path,typeof content==="string"?content:JSON.stringify(content));utimesSync(path,(now-ageMs)/1000,(now-ageMs)/1000);}
};
const record=(state:string,ageMs:number,extra:Record<string,unknown>={})=>({content:{version:1,origin:"x",platform:"linux",state,ready:false,stage:"tools",stageIndex:4,stageCount:5,attempts:9,refusal:null,updatedMs:now-ageMs,...extra},ageMs});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("native worker readiness matches the TypeScript oracle and publishes cancellable progress",async()=>{
 const executable=process.env.SEMIO_TEST_FLEET_READER!,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR!;
 const store=mkdtempSync(join(artifacts,"worker-readiness-"));
 try {
  for(const [name,input] of Object.entries(workerVectors.store)){
   const row=input as {ageMs?:number;heartbeatAgeMs?:number;state?:string;torn?:boolean};
   const {ageMs,heartbeatAgeMs,state,torn,...facts}=row;
   origin(store,name,{
    ...ageMs===undefined?{}:{"ready.json":record(state!,ageMs,facts)},
    ...heartbeatAgeMs===undefined?{}:{"head.json":{content:{},ageMs:heartbeatAgeMs}},
    ...torn?{"ready.json":{content:"{torn",ageMs:0}}:{},
    ...name!=="g1-working"?{}:{"ready-timings.json":{content:{runs:workerVectors.runs.map(({ageMs,...run})=>({...run,endedMs:now-ageMs}))},ageMs:1000}},
   });
  }
  await storeGateV1.settle(store);
  const expected=readReadyWorkersV1({store,nowMs:now});
  expect<Record<string,string>>(Object.fromEntries(expected.map(row=>[row.origin,row.liveness]))).toEqual(workerVectors.expected);
  expect(expected.find(row=>row.origin==="g1-working")?.recent).toEqual(workerVectors.recent);
  const child=Bun.spawn([executable,"--read-fleet","workers",store,String(now)],{stdout:"pipe",stderr:"pipe"});
  const messages=(await new Response(child.stdout).text()).trim().split("\n").map(line=>JSON.parse(line));
  expect(await child.exited).toBe(0);
  const validate=new Ajv({strict:false}).compile({definitions:fleetSchema.definitions,$ref:"#/definitions/WorkerReadMessage"});
  for(const message of messages)expect(validate(message),JSON.stringify(validate.errors)).toBe(true);
  const phase=messages.findIndex(message=>message.type==="readiness");
  expect(messages.slice(0,phase).filter(message=>message.type==="row").length).toBe(expected.length);
  expect(messages.slice(phase+1).some(message=>message.type==="recent"&&message.origin==="g1-working")).toBe(true);
  const published:Array<readonly ReadyWorkerRowV1[]>=[];
  expect(await collectReadyWorkersV1({store,nowMs:now,executable,publish:rows=>published.push(rows)})).toEqual(expected);
  expect(published[0]?.length).toBe(1);
  const scoped=Bun.spawn([executable,"--read-fleet","workers",store,String(now),"g1-working"],{stdout:"pipe",stderr:"pipe"});
  const selectedFrames=(await new Response(scoped.stdout).text()).trim().split("\n").map(line=>JSON.parse(line));
  expect(await scoped.exited).toBe(0);
  for(const frame of selectedFrames)expect(validate(frame),JSON.stringify(validate.errors)).toBe(true);
  expect(selectedFrames.filter(frame=>frame.type==="row").map(frame=>frame.row.origin).sort()).toEqual(expected.map(row=>row.origin));
  expect(selectedFrames.filter(frame=>frame.type==="recent")).toEqual([{type:"recent",origin:"g1-working",recent:workerVectors.recent}]);
  let readiness:readonly ReadyWorkerRowV1[]=[];
  const selected=await collectReadyWorkersV1({store,nowMs:now,executable,origin:"g1-working",publish:()=>{},ready:rows=>{readiness=rows;}});
  expect(readiness).toEqual(expected.map(row=>({...row,recent:null})));
  expect(selected).toEqual(expected.map(row=>row.origin==="g1-working"?row:{...row,recent:null}));
  const controller=new AbortController();
  let count=0;
  expect(await collectReadyWorkersV1({store,nowMs:now,executable,signal:controller.signal,publish:()=>{count++;controller.abort();}})).toBeUndefined();
  expect(count).toBe(1);
 } finally {rmSync(store,{recursive:true,force:true});}
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("a named native readiness observation completes beyond the fleet scan bound",async()=>{
 const executable=process.env.SEMIO_TEST_FLEET_READER!,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR!;
 const {maximumOrigins}=schema.definitions.WorkerReadPolicy.const;
 const store=mkdtempSync(join(artifacts,"worker-exact-readiness-"));
 try {
  for(let i=0;i<=maximumOrigins;i++)mkdirSync(join(store,"v1","origins",`worker-${String(i).padStart(3,"0")}`),{recursive:true});
  origin(store,workerVectors.namedReadiness.ready,{"ready.json":record("ready",1000,{ready:true,origin:workerVectors.namedReadiness.ready})});
  await storeGateV1.settle(store);
  for(const [liveness,onlyOrigin] of Object.entries(workerVectors.namedReadiness)){
   const observations:unknown[]=[];
   const rows=await collectReadyWorkersV1({store,nowMs:now,executable,onlyOrigin,publish:()=>{},ready:(seen,complete)=>observations.push({origins:seen.map(row=>row.origin),complete})});
   expect(observations).toEqual([{origins:[onlyOrigin],complete:true}]);
   expect(rows).toHaveLength(1);
   expect(rows?.[0]).toMatchObject({origin:onlyOrigin,liveness});
   const signal=new AbortController().signal;
   expect(await readNamedReadyWorkerV1({store,nowMs:now,executable,origin:onlyOrigin,signal})).toMatchObject({origin:onlyOrigin,liveness});
  }
 } finally {rmSync(store,{recursive:true,force:true});}
});

test.skipIf(!process.env.SEMIO_TEST_FLEET_READER)("native readiness stops on a backpressured pipe and preserves partial results at the scan bound",async()=>{
 const executable=process.env.SEMIO_TEST_FLEET_READER!,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR!;
 const {maximumOrigins}=schema.definitions.WorkerReadPolicy.const;
 const store=mkdtempSync(join(artifacts,"worker-readiness-"));
 try {
  const dirs=join(store,"v1","origins");
  for(let i=0;i<=maximumOrigins;i++)mkdirSync(join(dirs,`worker-${String(i).padStart(3,"0")}`),{recursive:true});
  const controller=new AbortController();
  let latest:readonly ReadyWorkerRowV1[]=[];
  expect(await collectReadyWorkersV1({store,nowMs:now,executable,signal:controller.signal,publish:rows=>{latest=rows;}})).toBeUndefined();
  expect(latest).toHaveLength(maximumOrigins);
  expect(latest.every(row=>row.liveness==="absent")).toBe(true);
  for(let i=0;i<8;i++){
   const refusal={code:"readiness-fixture",en:"x".repeat(90000),de:"y".repeat(90000)};
   origin(store,`worker-${String(i).padStart(3,"0")}`,{"ready.json":record("backoff",1000,{refusal})});
  }
  const child=spawn(executable,["--read-fleet","workers",store,String(now)],{stdio:["ignore","pipe","ignore"],windowsHide:true});
  child.stdout.pause();
  try{
   const code=await new Promise<number|null>((resolve,reject)=>{child.once("exit",resolve);child.once("error",reject);});
   expect(code).toBe(124);
  }finally{child.stdout.destroy();if(child.exitCode===null)child.kill("SIGKILL");}
 }finally{rmSync(store,{recursive:true,force:true});}
},12_000);

test("a stale running record of a machine that went away is offline, a live one working, a silent sidecar silent, an origin with only its enrolment absent and the group server no worker at all",async()=>{
 const store=mkdtempSync(join(tmpdir(),"semio-workers-"));
 try{
  origin(store,"g1-m04",{"ready.json":record("running",86_400_000),"pool.json":{content:{},ageMs:86_400_000}});
  origin(store,"g1-m01",{"ready.json":record("running",5_000,{platform:"macos",stage:"workspace",stageIndex:5}),"pool.json":{content:{},ageMs:3_000}});
  origin(store,"g1-m12",{"ready.json":record("backoff",3_600_000,{refusal:{code:"stage-timeout",en:"e",de:"d"},fault:"error: Cannot find module './x.mjs'",lastFailure:{stage:"native",atMs:1,exit:1,code:"stage-failed",fault:"error: older"}}),"attest.json":{content:{},ageMs:2_000}});
  origin(store,"g1-m09",{"fleet-auth.json":{content:{},ageMs:700_000_000}});
  origin(store,"g1-server",{"pool.json":{content:{},ageMs:1_000}});
  await storeGateV1.settle(store);
  const rows=readReadyWorkersV1({store,nowMs:now}),by=(name:string)=>rows.find(row=>row.origin===name)!;
  expect(rows.map(row=>row.origin)).toEqual(["g1-m01","g1-m04","g1-m09","g1-m12"]);
  expect(by("g1-m04")).toMatchObject({liveness:"offline",recorded:"running",stage:"tools",attempts:9,recordAgeSeconds:86_400,heartbeatAgeSeconds:86_400});
  expect(by("g1-m01")).toMatchObject({liveness:"working",platform:"macos",stage:"workspace",stageIndex:5,recordAgeSeconds:5,heartbeatAgeSeconds:3});
  expect(by("g1-m12")).toMatchObject({liveness:"silent",refusal:{code:"stage-timeout"},fault:"error: Cannot find module './x.mjs'"});
  expect(by("g1-m12").lastFault).toBe("error: older");expect(by("g1-m01").lastFault).toBeNull();
  expect(by("g1-m01").fault).toBeNull();expect(by("g1-m04").fault).toBeNull();
  expect(by("g1-m09")).toMatchObject({liveness:"absent",recorded:null,recordAgeSeconds:null,heartbeatAgeSeconds:null});
  for(const selected of [by("g1-m01"),by("g1-m09"),by("g1-m12")]){
   const observed=await collectReadyWorkersV1({store,nowMs:now,onlyOrigin:selected.origin,publish:()=>{}});
   expect(observed).toEqual([selected]);
  }
  for(const selected of ["g1-server","missing","../origins"]){
   expect(await collectReadyWorkersV1({store,nowMs:now,onlyOrigin:selected,publish:()=>{}})).toEqual([]);
  }
  expect(rows.some(row=>row.origin==="g1-server")).toBe(false);
  expect(READY_OFFLINE_SECONDS_V1).toBe(P.offlineMilliseconds/1000);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("a missing store, a broken record and a record of a wrong shape give no row, absent or the safe default and never throw",async()=>{
 expect(readReadyWorkersV1({store:join(tmpdir(),"semio-workers-none-"+process.pid),nowMs:now})).toEqual([]);
 const store=mkdtempSync(join(tmpdir(),"semio-workers-"));
 try{
  origin(store,"g1-m02",{"ready.json":{content:"{not json",ageMs:1_000}});
  origin(store,"g1-m03",{"ready.json":{content:{state:7,ready:false,updatedMs:now-1_000,stageIndex:-3,refusal:{code:1}},ageMs:1_000},"pool.json":{content:{},ageMs:1_000}});
  await storeGateV1.settle(store);
  const rows=readReadyWorkersV1({store,nowMs:now});
  expect(rows[0]).toMatchObject({origin:"g1-m02",liveness:"absent"});
  expect(rows[1]).toMatchObject({origin:"g1-m03",liveness:"idle",stage:null,stageIndex:0,refusal:null});
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("the recent runs of a stage count how they ended inside the window, per cause, and a worker row carries them from its published timings",async()=>{
 const run=(stage:string,outcome:string,agoHours:number,seconds:number)=>({stage,outcome,endedMs:now-agoHours*3_600_000,seconds});
 const timings={version:1,origin:"g1-m01",runs:[run("workspace","stalled",1,900),run("workspace","stalled",2,1_100),run("workspace","stage-failed",3,60),run("workspace","stage-timeout",4,7_000),run("workspace","ok",5,3_000),run("workspace","stalled",13,5_000),run("tools","stalled",1,10)]};
 expect(readyRecentRunsV1(timings,"workspace",now)).toEqual({hours:12,ok:1,failed:1,stalled:2,timedOut:1,seconds:12_060});
 expect(readyRecentRunsV1(timings,"workspace",now,0.5)).toBeNull();
 expect(readyRecentRunsV1(timings,"workspace",now,1.5)).toEqual({hours:1.5,ok:0,failed:0,stalled:1,timedOut:0,seconds:900});
 expect(readyRecentRunsV1(timings,"tools",now,12)).toEqual({hours:12,ok:0,failed:0,stalled:1,timedOut:0,seconds:10});
 expect(readyRecentRunsV1(timings,null,now)).toBeNull();
 expect(readyRecentRunsV1({runs:"x"},"workspace",now)).toBeNull();
 expect(readyRecentRunsV1(null,"workspace",now)).toBeNull();
 expect(readyRecentRunsV1({runs:[null,{stage:"workspace",endedMs:"soon",outcome:"ok"},7]},"workspace",now)).toBeNull();
 const store=mkdtempSync(join(tmpdir(),"semio-workers-"));
 try{
  origin(store,"g1-m01",{"ready.json":record("running",5_000,{platform:"macos",stage:"workspace",stageIndex:5}),"ready-timings.json":{content:timings,ageMs:60_000},"pool.json":{content:{},ageMs:3_000}});
  origin(store,"g1-m02",{"ready.json":record("running",5_000,{stage:"workspace"}),"ready-timings.json":{content:"{torn",ageMs:60_000},"pool.json":{content:{},ageMs:3_000}});
  origin(store,"g1-m03",{"ready.json":record("running",5_000,{stage:"workspace"}),"pool.json":{content:{},ageMs:3_000}});
  await storeGateV1.settle(store);
  const rows=readReadyWorkersV1({store,nowMs:now}),by=(name:string)=>rows.find(row=>row.origin===name)!;
  expect(by("g1-m01").recent).toEqual({hours:12,ok:1,failed:1,stalled:2,timedOut:1,seconds:12_060});
  expect(by("g1-m02").recent).toBeNull();
  expect(by("g1-m03").recent).toBeNull();
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("a named peer requires one closed terminal receipt for its own origin",()=>{
 const valid=new Ajv({strict:false}).compile({definitions:fleetSchema.definitions,$ref:"#/definitions/WorkerReadMessage"});
 const row={origin:"selected",platform:"windows",liveness:"ready" as const,recorded:"ready",stage:null,stageIndex:0,stageCount:0,
  attempts:0,recordAgeSeconds:0,heartbeatAgeSeconds:0,refusal:null,fault:null,lastFault:null,recent:null};
 const frames={
  row:{type:"row",row},decoy:{type:"row",row:{...row,origin:"other"}},
  readiness:{type:"readiness",complete:true},incomplete:{type:"readiness",complete:false},complete:{type:"complete",complete:true},
  recent:{type:"recent",origin:"selected",recent:null},decoyRecent:{type:"recent",origin:"other",recent:null},
 } as const;
 for(const test of namedSequence.cases){
  const receipt=namedWorkerReceiptV1(row.origin);
  const items=test.frames.map(frame=>frames[frame as keyof typeof frames]);
  expect(items.every(frame=>valid(frame)),test.name).toBe(true);
  expect(items.every(frame=>receipt.accept(frame))&&receipt.held(test.exit===0)!==undefined,test.name).toBe(test.accepted);
 }
});


test("asynchronous fallback preserves worker oracle and bounded cancellation",async()=>{
 const store=mkdtempSync(join(tmpdir(),"async-workers-"));
 try{
  for(const [name,input] of Object.entries(workerVectors.store)){
   const row=input as {ageMs?:number;heartbeatAgeMs?:number;state?:string;torn?:boolean};
   const {ageMs,heartbeatAgeMs,state,torn,...facts}=row;
   origin(store,name,{
    ...ageMs===undefined?{}:{"ready.json":record(state!,ageMs,facts)},
    ...heartbeatAgeMs===undefined?{}:{"head.json":{content:{},ageMs:heartbeatAgeMs}},
    ...torn?{"ready.json":{content:"{torn",ageMs:0}}:{},
    ...name!=="g1-working"?{}:{"ready-timings.json":{content:{runs:workerVectors.runs.map(({ageMs,...run})=>({...run,endedMs:now-ageMs}))},ageMs:1000}},
   });
  }
  await storeGateV1.settle(store);
  const signal=new AbortController().signal;
  const rows=await readReadyWorkersAsyncV1({store,nowMs:now,signal});
  expect(rows).toEqual(readReadyWorkersV1({store,nowMs:now}));
  const db=new Database(":memory:");
  try{
   for(const row of rows){
    const source=(workerVectors.store as Record<string,{ageMs?:number;heartbeatAgeMs?:number;state?:string;ready?:boolean;refreshing?:boolean}>)[row.origin]!;
    const expected=db.query("select case when ?1 is null then 'absent' when min(?1,coalesce(?2,9223372036854775807))>=?3 then 'offline' when (?4 in ('running','waiting','backoff') and not ?5 or (?5 and ?4='ready' and ?6)) and ?1>=?7 and not (?5 and ?2 is not null and ?2<?7) then 'silent' when not ?5 and ?4 in ('running','waiting','backoff') and ?1<?7 then 'working' when ?5 then 'ready' else 'idle' end as state")
     .get(source.ageMs??null,source.heartbeatAgeMs??null,P.offlineMilliseconds,source.state??null,Number(source.ready===true),Number(source.refreshing===true),P.statusHeartbeatMilliseconds*P.silentBeatsMaximum) as {state:string};
    expect(row.liveness,row.origin).toBe(expected.state);
   }
  }finally{db.close();}
  const stalled={names:async()=>new Promise<string[]>(()=>{}),directory:async()=>true,json:async()=>null,mtime:async()=>0};
  const controller=new AbortController();let fired=false;
  const timer=setTimeout(()=>{fired=true;controller.abort(Error("cancelled"));},20);
  try{
   await expect(readReadyWorkersAsyncV1({store,nowMs:now,signal:controller.signal},stalled)).rejects.toThrow("cancelled");
   expect(fired).toBe(true);
  }finally{clearTimeout(timer);}
  const tooMany={...stalled,names:async()=>Array.from({length:513},(_,i)=>`worker-${i}`)};
  await expect(readReadyWorkersAsyncV1({store,nowMs:now,signal},tooMany)).rejects.toThrow("origin limit");
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("async fallback limits active rows and treats unreadable evidence as absent",async()=>{
 const store=mkdtempSync(join(tmpdir(),"async-bound-"));
 try{
  await storeGateV1.settle(store);let active=0,peak=0;
  const io={
   names:async()=>Array.from({length:20},(_,i)=>`worker-${String(i).padStart(2,"0")}`).reverse(),
   directory:async()=>true,
   json:async()=>{active++;peak=Math.max(peak,active);try{await Bun.sleep(2);throw Error("unreadable");}finally{active--;}},
   mtime:async()=>{throw Error("unreadable");},
  };
  const rows=await readReadyWorkersAsyncV1({store,nowMs:now,signal:new AbortController().signal},io);
  expect(rows.length).toBe(20);
  expect(rows.every(row=>row.liveness==="absent")).toBe(true);
  expect(rows.map(row=>row.origin)).toEqual([...rows.map(row=>row.origin)].sort());
  expect(peak).toBeLessThanOrEqual(2*schema.definitions.WorkerReadPolicy.const.parallelism);
 }finally{rmSync(store,{recursive:true,force:true});}
});
