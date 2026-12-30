/** ⌛️ Contract: a degraded worker that withholds a capability yields its overdue retry to other work only for a bounded time, longer after each further failure, and runs one stage at a time.
 * @see ../../🩹️degraded/🟦️.ts @see ./🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyBackoffV1,readyDigestsV1,runReadyV1,type ReadyCodeV1,type ReadyLocalStateV1,type ReadyPortsV1} from "../../🟦️.ts";
import {readyYieldBoundedV1} from "../../🩹️degraded/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));

test("the bounded yield equals the vectors and an independent Python reading",()=>{
 const run=spawnSync("python3",["-I",here("./🐍️.py"),here("../../🧬️schema/🔣️.json"),here("./🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as boolean[];
 vectors.cases.forEach((row,index)=>{
  const got=readyYieldBoundedV1(row.record,(row.record?.nextAttemptMs??1_000_000)+row.overdueMilliseconds,row.changed);
  expect(got,row.name).toBe(row.yields);
  expect(expected[index],row.name).toBe(row.yields);
 });
});

/** ⏩️ The clock jumps to two seconds before the next allowed run, since an overdue loop that yields polls every 250 ms; `turns` bounds a loop that would spin without moving it. */
for(const fixture of vectors.loop)test(fixture.name,async()=>{
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)}),directory=mkdtempSync(join(tmpdir(),"ready-yield-limit-"));scratch.push(directory);
 const start=1_000_000_000,controller=new AbortController(),runs:{stage:string;atMs:number;due:number}[]=[],said:string[]=[];
 const failed=digest.stages.find(stage=>stage.name==="workspace")!;
 let now=start,active=0,most=0,turns=0;
 let state:ReadyLocalStateV1={...emptyReadyStateV1(),readyMs:start-1,attempts:fixture.attempts,
  stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:fixture.stale.includes(stage.name)?"old":digest.stages.find(row=>row.name===stage.name)!.digest,doneMs:start-1000}])),
  failure:{digest:digest.digest,stage:"workspace",stageDigest:fixture.changed?"old-inputs":failed.digest,attempts:fixture.attempts,exit:1,code:fixture.code as ReadyCodeV1,atMs:start-60_000,nextAttemptMs:start,tail:["failure"]}};
 const ports:ReadyPortsV1={
  server:false,now:()=>now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{now=Math.max(now+milliseconds,state.failure!.nextAttemptMs+fixture.limitsMinutes[Math.min(runs.length,fixture.limitsMinutes.length-1)]!*60_000-2_000);await new Promise<void>(done=>setTimeout(done,0));if(now-start>86_400_000||signal.aborted)controller.abort();},
  digests:async()=>{if(++turns>100)controller.abort();return digest;},
  state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
  marker:{exists:()=>true,write:()=>{}},
  repoPresent:()=>true,human:()=>false,releaseBuild:()=>true,
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{
   most=Math.max(most,++active);
   runs.push({stage:stage.name,atMs:now,due:state.failure!.nextAttemptMs});
   await new Promise<void>(done=>setTimeout(done,5));
   active--;
   if(runs.length>=fixture.runs.length)controller.abort();
   const failing=runs.length<=fixture.failures;
   return{exit:failing?1:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:512,tail:failing?["error: could not compile"]:[]};
  },
  status:{update:()=>{}},say:line=>{said.push(line);},
 };
 await runReadyV1(ports,controller.signal);
 expect(runs.map(row=>row.stage)).toEqual(fixture.runs);
 expect(most).toBe(1);
 expect(turns).toBeLessThanOrEqual(100);
 fixture.limitsMinutes.forEach((minutes,index)=>{
  const row=runs[index]!,late=row.atMs-row.due-minutes*60_000;
  expect(late,`run ${index+1}`).toBeGreaterThanOrEqual(0);
  expect(late,`run ${index+1}`).toBeLessThanOrEqual(240_000);
  if(index>0)expect(row.due-runs[index-1]!.atMs,`pause ${index}`).toBeGreaterThanOrEqual(readyBackoffV1(fixture.attempts+index,0));
 });
 expect(said.filter(line=>line.includes("min overdue")&&line.includes("fällig")).length).toBe(fixture.limitsMinutes.length);
});
