/** 🥵️ Contract: a speculative stage that the machine's own work starved is no failure: class, bound, wait and kept failure equal the shared vectors and the independent Python model; the loop raises no attempt, degrades nothing, reports no blocker and retries with a growing wait; a broken workspace still degrades; the watcher ends a run the gate keeps taking back.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {closeSync,mkdirSync,mkdtempSync,openSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {READY_STARVED_POLICY_V1 as P,readyStarvedBoundV1,readyStarvedFailureV1,readyStarvedPreemptionsV1,readyStarvedV1,readyStarvedWaitV1,readyStarvationStatusV1,readyStarvationV1,type ReadyStarvationV1} from "../🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import READY_SCHEMA from "../../🧬️schema/🔣️.json" with {type:"json"};
import {READY_STATUS_SCHEMA_V1,READY_POLICY_V1,READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,runReadyStageV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStatusV1} from "../../🟦️.ts";

setDefaultTimeout(600_000);
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const lines=(name:string):string[]=>vectors.runs.find(row=>row.name.startsWith(name))!.input.lines;

test("class, preemption count, bound, wait and kept failure equal the vectors and the Python model",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("../../🔬️stage-cause/🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout);
 vectors.runs.forEach((row,index)=>{expect(readyStarvedV1(row.input),row.name).toBe(row.starved);expect(model.runs[index].starved,row.name).toBe(row.starved);expect(readyStarvedPreemptionsV1(row.input.lines),row.name).toBe(model.runs[index].preemptions);});
 vectors.bounds.forEach((row,index)=>{expect(readyStarvedBoundV1(row.input),JSON.stringify(row)).toBe(row.bound as never);expect(model.bounds[index]).toBe(row.bound);});
 vectors.waits.forEach((row,index)=>{expect(readyStarvedWaitV1(row.count,row.unit),JSON.stringify(row)).toBe(row.milliseconds);expect(model.waits[index]).toBe(row.milliseconds);});
 vectors.failures.forEach((row,index)=>{const failure=readyStarvedFailureV1(row as never);expect(failure,row.name).toMatchObject(row.expected);expect(failure,row.name).toEqual(model.failures[index]);});
  vectors.starvations.forEach((row,index)=>{const count=row.steps.reduce<ReadyStarvationV1|undefined>((previous,step)=>readyStarvationV1(previous,step.stage,step.atMs),undefined)!;expect(count,row.name).toMatchObject(row.expected);expect(readyStarvationStatusV1(count),row.name).toEqual(model.starvations[index]);});
 expect(P.texts.starved.en.length*P.texts.starved.de.length).toBeGreaterThan(0);
 expect(schema.definitions.Policy.const.preemptionMaximum).toBeLessThan(5);
});

function world(results:(call:number)=>Partial<ReadyRunResultV1>,sleeps:number,failure:ReadyLocalStateV1["failure"]=null,attempts=0){
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)}),directory=mkdtempSync(join(tmpdir(),"ready-starved-"));scratch.push(directory);
 const shared:{now:number;state:ReadyLocalStateV1}={now:1_000_000,state:{...emptyReadyStateV1(),readyMs:1,attempts,failure:failure===null?null:{...failure,digest:digest.digest},stages:Object.fromEntries(digest.stages.filter(stage=>stage.name!=="workspace").map(stage=>[stage.name,{digest:stage.digest,doneMs:999_000}]))}};
 shared.state.stages.workspace={digest:"old",doneMs:999_000};
 const controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[],calls:number[]=[],reports:unknown[]=[];
 let count=0;
 const ports:ReadyPortsV1={
  server:false,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,0));if(++count>=sleeps||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>true,write:()=>{}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{
   expect(stage.name).toBe("workspace");calls.push(shared.now);
   return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:shared.now,peakMegabytes:512,tail:[],...results(calls.length)};
  },
  inflight:()=>undefined,blocker:report=>{reports.push(report);},
  status:{update:patch=>{updates.push(patch);}},say:()=>{},
 };
 return{ports,controller,updates,calls,reports,shared};
}

test("a preempted workspace run raises no attempt, degrades nothing, reports no blocker and retries with a growing wait",async()=>{
 const starved={exit:1,preemptions:2,tail:lines("g1-m21")},w=world(()=>starved,300);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls.length).toBeGreaterThanOrEqual(5);
 expect(w.shared.state.attempts).toBe(0);
 expect(w.shared.state.failure?.code).toBe("host-starved");
 expect(w.shared.state.starvation).toMatchObject({stage:"workspace",count:w.calls.length,firstMs:w.calls[0]!});
 const published=w.updates.map(update=>update.starvation).filter(row=>row!=null).at(-1)!;
 expect(published.en).toContain("waited for memory");expect(published.de).toContain("auf Speicher");
 expect(validateJsonSchemaSubset(READY_STATUS_SCHEMA_V1.properties.starvation,published,READY_SCHEMA)).toEqual([]);
 expect(w.reports).toEqual([]);
 expect(w.updates.some(update=>update.degraded!=null)).toBe(false);
 expect(w.updates.some(update=>update.ready===false&&update.state==="backoff")).toBe(false);
 const gaps=w.calls.slice(1).map((at,index)=>at-w.calls[index]!);
 expect(gaps[1]!).toBeGreaterThan(gaps[0]!);
 for(const gap of gaps)expect(gap).toBeLessThanOrEqual(P.retryMaximumMilliseconds+READY_POLICY_V1.idlePollMilliseconds);
});

test("a run stopped while it waited for host capacity is never counted as a stall",async()=>{
 const w=world(()=>({exit:130,stalled:true,tail:lines("g1-m07: stopped")}),120);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls.length).toBeGreaterThanOrEqual(4);
 expect(w.shared.state.failure?.code).toBe("host-starved");
 expect(w.shared.state.attempts).toBe(0);
});

test("a run that really ended resets the count",async()=>{
 const w=world(call=>call<3?{exit:1,preemptions:2,tail:lines("g1-m21")}:{},300);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls.length).toBe(3);
 expect(w.shared.state.starvation).toBeUndefined();
 expect(w.updates.map(update=>update.starvation).filter(row=>row!==undefined).at(-1)).toBeNull();
});

test("a broken project graph still degrades the worker and names its cause",async()=>{
 const w=world(()=>({exit:75,tail:lines("g1-m07: a broken")}),200);
 await runReadyV1(w.ports,w.controller.signal);
 const degraded=w.updates.find(update=>update.degraded!=null)!;
 expect(degraded.degraded).toMatchObject({stage:"workspace",capabilitiesWithheld:["cargo","run"]});
 expect(degraded.degraded!.fault).toContain("The project graph could not be read");
});

test("a worker that was already degraded stays so through a starved run",async()=>{
 const stage=STAGES.find(row=>row.name==="workspace")!,digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)});
 const failure={digest:"",stage:stage.name,stageDigest:digest.stages.find(row=>row.name===stage.name)!.digest,attempts:3,exit:1,code:"stage-failed" as const,nextAttemptMs:0,atMs:999_000,tail:["error: broken"]};
 const w=world(()=>({exit:1,preemptions:3,starved:true,tail:[]}),20,failure,3);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls.length).toBeGreaterThanOrEqual(1);
 expect(w.shared.state.failure).toMatchObject({code:"stage-failed",tail:failure.tail});
 expect(w.shared.state.starvation?.count).toBeGreaterThanOrEqual(1);
 expect(w.shared.state.attempts).toBe(3);
});

test.skipIf(process.platform==="win32")("the watcher ends a speculative run the gate keeps taking back",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-starved-watch-"));scratch.push(root);
 const directory=join(root,...READY_POLICY_V1.directory),log=join(directory,"workspace.log"),exitFile=join(directory,"workspace.exit");
 mkdirSync(directory,{recursive:true});
 writeFileSync(log,`${lines("g1-m21")[0]}\n`.repeat(P.preemptionMaximum));
 const fake=`const fs=require("node:fs");process.once("SIGTERM",()=>{fs.writeFileSync(process.argv[1],JSON.stringify({exit:143,signal:null,spawnFailed:false,endedMs:Date.now()}));process.exit(143);});setTimeout(()=>process.exit(1),60000);`;
 const out=openSync(log,"a");
 const child=spawn(process.execPath,["-e",fake,exitFile],{cwd:root,stdio:["ignore",out,out],detached:true});closeSync(out);
 const ended=new Promise<number|string|null>(resolve=>child.once("exit",(code,signal)=>resolve(code??signal)));
 const stop=new AbortController(),limit=setTimeout(()=>stop.abort(),300_000);
 try{
  await Bun.sleep(500);
  const startedMs=Date.now(),stage=STAGES.find(row=>row.name==="workspace")!;
  writeFileSync(join(directory,READY_POLICY_V1.inflightName),JSON.stringify({stage:stage.name,pid:child.pid,startedMs,exitFile,log}));
  const result=await runReadyStageV1({root,environment:{...process.env},stage,speed:1,signal:stop.signal,jobs:1,onLine:()=>undefined});
  expect(result).toMatchObject({starved:true,preemptions:P.preemptionMaximum,timedOut:false,cancelled:false});
  expect(await ended).toBe(143);
 }finally{clearTimeout(limit);child.kill("SIGKILL");}
});

test("an adopted other stage that ends starved raises no attempt and leaves a real failure of another stage in place",async()=>{
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)});
 for(const previous of [null,{digest:"",stage:"tools",stageDigest:digest.stages.find(row=>row.name==="tools")!.digest,attempts:2,exit:1,code:"stage-failed" as const,nextAttemptMs:0,atMs:999_000,tail:["error: tools broke"]}]){
  const w=world(()=>({}),4,previous,previous===null?0:2);
  delete w.shared.state.stages.native;
  let ends=0;
  await runReadyV1({...w.ports,run:async()=>({exit:1,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:w.shared.now,peakMegabytes:1,tail:[],...ends++===0?{preemptions:3,starved:true as const,stage:"workspace"}:{launchDeferred:true as const}})},w.controller.signal);
  expect(w.shared.state.failure).toMatchObject(previous===null?{stage:"workspace",code:"host-starved"}:{stage:"tools",code:"stage-failed"});
  expect(w.shared.state.attempts).toBe(previous===null?0:2);
  expect(w.shared.state.starvation?.stage).toBe("workspace");
  expect(w.reports).toEqual([]);
 }
});
