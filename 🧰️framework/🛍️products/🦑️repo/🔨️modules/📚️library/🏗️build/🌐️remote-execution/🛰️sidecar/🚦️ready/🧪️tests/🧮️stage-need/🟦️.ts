import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{READY_POLICY_V1 as P,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyJobsV1,readyStageNeedLearnedMegabytesV1,readyStageNeedMegabytesV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1}from"../../🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

/** 🧮️ Contract: the start gate of a stage needs the floor plus the measured peak of the whole tree of that stage (the entitlement learned from its completed runs), the loop asks the gate about the stage it is about to start, a wait for a warden hold or free memory never expires into a stage launch.
 * @see ../../🟦️.ts */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}).stdout) as number[];

function world(memory:(stage?:string)=>ReturnType<ReadyPortsV1["memory"]>,stopAfterSleeps:number){
 const shared={state:emptyReadyStateV1() as ReadyLocalStateV1,marker:false,now:1_000_000},controller=new AbortController(),sleeps:number[]=[],calls:string[]=[];
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)}),directory=mkdtempSync(join(tmpdir(),"ready-need-"));scratch.push(directory);
 const ports:ReadyPortsV1={
  server:false,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{sleeps.push(milliseconds);shared.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,1));if(sleeps.length>=stopAfterSleeps||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),
  memory,
  run:async stage=>{calls.push(stage.name);return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:shared.now,peakMegabytes:512,tail:[]};},
  status:{update:()=>undefined},say:()=>undefined,
 };
 return{ports,controller,sleeps,calls};
}

test("the measured need of a stage equals an independent Python reading of the stage claim policy",()=>{
 cases.needs.forEach((row,index)=>expect(readyStageNeedMegabytesV1({totalMegabytes:row.total,stage:row.stage,runs:row.runs,...("hintMegabytes" in row)?{hintMegabytes:row.hintMegabytes as number}:{}}),row.name).toBe(oracle[index]!));
 expect(oracle).toEqual(cases.needs.map(row=>row.need));
});

test("the loop asks the memory gate about the stage it is about to start",async()=>{
 const asked:(string|undefined)[]=[];
 const w=world(stage=>{asked.push(stage);return{availableMegabytes:8192,ok:true};},3);
 await runReadyV1(w.ports,w.controller.signal);
 expect(asked.length).toBeGreaterThan(0);expect(asked[0]).toBe("native");
});

test("a warden hold never launches a stage and a worker whose memory stays below the learned need starts degraded after the ordinary limit",async()=>{
 const poll=P.memoryPollMilliseconds,ordinary=Math.floor(P.memoryWaitMaximumMilliseconds/poll),hold=Math.floor(P.memoryHoldWaitMaximumMilliseconds/poll);
 const held=world(()=>({availableMegabytes:8000,ok:false,floorMegabytes:1310,heldByWarden:true}),ordinary+10);
 await runReadyV1(held.ports,held.controller.signal);
 expect(held.calls,"a warden hold is not waited out after the ordinary limit").toEqual([]);
 const long=world(()=>({availableMegabytes:8000,ok:false,floorMegabytes:1310,heldByWarden:true}),hold+10);
 await runReadyV1(long.ports,long.controller.signal);
 expect(long.calls,"the hold limit does not authorize launch").toEqual([]);
 const free=world(()=>({availableMegabytes:1377,ok:false,floorMegabytes:5944,needMegabytes:4634}),ordinary+10);
 await runReadyV1(free.ports,free.controller.signal);
 expect(free.calls[0],"a small worker is never refused for ever: after the ordinary limit it starts degraded").toBe("native");
 const bare=world(()=>({availableMegabytes:1000,ok:false,floorMegabytes:5944,needMegabytes:4634}),ordinary+10);
 await runReadyV1(bare.ports,bare.controller.signal);
 expect(bare.calls,"below the bare floor even the degraded start waits").toEqual([]);
});

test("a stage starts when a sustained memory wait clears",async()=>{
 let samples=0;
 const w=world(()=>({availableMegabytes:++samples>=3?8192:1000,ok:samples>=3,floorMegabytes:2000}),5);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls[0]).toBe("native");
});

test("a need learned on a bigger machine is clamped to what a 16, 32 and 64 GB host admits, and the stage runs with the jobs that need pays for",()=>{
 const rows=cases.needs.filter(row=>row.name.startsWith("learned on a bigger machine"));expect(rows.map(row=>row.total)).toEqual([16384,32768,65536]);
 for(const row of rows){
  const learned=readyStageNeedLearnedMegabytesV1({totalMegabytes:row.total,stage:row.stage,runs:row.runs}),clamped=readyStageNeedMegabytesV1({totalMegabytes:row.total,stage:row.stage,runs:row.runs});
  expect(clamped).toBe(row.need);expect(learned).toBeGreaterThan(clamped);
  const floor=Math.min(P.memoryFloorMegabytes,Math.max(P.memoryFloorMinimumMegabytes,Math.floor(row.total*P.memoryFloorShareBasisPoints/10000)));
  expect(floor+clamped).toBeLessThanOrEqual(Math.floor(row.total*P.stageNeedShareBasisPoints/10000));
 }
 const jobs=rows.map(row=>readyJobsV1({cores:8,availableMegabytes:null,needMegabytes:row.need,learnedNeedMegabytes:Math.ceil(row.runs[0]!.peakMegabytes!*1.25)}));
 const python=spawnSync("python3",["-I","-c","import json,sys\nr=json.loads(sys.argv[1])\nprint(json.dumps([max(1,(7*n)//l) if l>n>0 else 7 for n,l in r]))",JSON.stringify(rows.map(row=>[row.need,Math.ceil(row.runs[0]!.peakMegabytes!*1.25)]))],{encoding:"utf8"});
 expect(JSON.parse(python.stdout)).toEqual(jobs);expect(jobs[0]!).toBeLessThan(jobs[2]!);expect(jobs[0]!).toBeGreaterThanOrEqual(1);
 expect(readyJobsV1({cores:8,availableMegabytes:null})).toBe(7);
});
