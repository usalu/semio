/** ✋️ A held stage is never started: decision vectors checked against an independent Python model, and the loop over in-memory ports. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {READY_POLICY_V1 as P,READY_STAGES_V1 as STAGES,createReadyLeaseV1,createReadyPortsV1,emptyReadyStateV1,readyDecideV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url)),names=STAGES.map(stage=>stage.name),held=P.held.map(row=>row.stage);
const scratch:string[]=[];
const temp=()=>{const directory=mkdtempSync(join(tmpdir(),"ready-held-"));scratch.push(directory);return directory;};
afterAll(()=>{for(const directory of scratch)rmSync(directory,{recursive:true,force:true});});

test("the decisions with held stages equal the vectors and the independent Python model",()=>{
 const stages=vectors.stages.map(name=>({name,digest:name}));
 const ours=vectors.cases.map(row=>readyDecideV1({server:false,digest:"d",stages,done:Object.fromEntries(row.done.map(name=>[name,name])),marker:false,repo:true,human:false,lease:"free",inflight:row.inflight,memoryOk:true,held:row.held,...row.recent===null?{}:{recent:row.recent},failure:row.failure===null?null:{digest:"d",...row.failure},now:row.now}));
 expect(ours).toEqual(vectors.cases.map(row=>row.expected) as typeof ours);
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual({held:["fleet-host","native","worker-status"],decisions:ours});
});

const digest=readyDigestsV1({platform:"linux",hash:()=>"b".repeat(64)});
function world(options:Readonly<{done:readonly string[];state?:Partial<ReadyLocalStateV1>;marker?:boolean;repo?:boolean;heal?:boolean;sleeps?:number}>){
 let now=1_000_000,state:ReadyLocalStateV1={...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>options.done.includes(row.name)).map(row=>[row.name,{digest:row.digest,doneMs:1}])),...options.state},marker=options.marker??false,beats=0;
 const controller=new AbortController(),calls:string[]=[],said:string[]=[],sleeps:number[]=[],updates:Partial<ReadyStatusV1>[]=[];
 const ports:ReadyPortsV1={
  server:false,held:P.held,now:()=>now,jitter:0,cores:4,
  sleep:async milliseconds=>{sleeps.push(milliseconds);now+=milliseconds;if(sleeps.length>=(options.sleeps??25))controller.abort();},
  digests:async()=>digest,state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
  marker:{exists:()=>marker,write:()=>{marker=true;}},repoPresent:()=>options.repo??true,human:()=>false,
  lease:createReadyLeaseV1({directory:temp(),owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{calls.push(stage.name);return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:1,tail:[]};},
  status:{update:patch=>{updates.push(patch);},heartbeat:()=>{beats++;}},say:line=>{said.push(line);},
  ...options.heal===true?{greenHeal:{claim:()=>calls.length?null:{},line:()=>undefined,ended:async()=>undefined} as unknown as NonNullable<ReadyPortsV1["greenHeal"]>}:{},
 };
 return{ports,controller,calls,said,sleeps,updates,beats:()=>beats,last:()=>Object.assign({},...updates) as Partial<ReadyStatusV1>};
}
const without=(...missing:string[])=>names.filter(name=>!missing.includes(name));

test("a held stage is never run: the status waits with stage-held, the line is said once and the long poll keeps the heartbeat",async()=>{
 for(const stage of held){
  const w=world({done:without(stage)});
  await runReadyV1(w.ports,w.controller.signal);
  expect(w.calls,stage).toEqual([]);
  expect(w.last()).toMatchObject({state:"waiting",ready:false,stage,refusal:{code:"stage-held"}});
  expect(w.said.filter(line=>line.includes("is held"))).toHaveLength(1);
  expect(Math.max(...w.sleeps)).toBeLessThanOrEqual(P.statusHeartbeatMilliseconds);
  expect(w.beats()).toBeGreaterThan(0);
  expect(w.updates.some(patch=>patch.state==="backoff"||patch.state==="running")).toBe(false);
 }
});

test("the stages before a held stage run and the stages behind it wait",async()=>{
 const w=world({done:["native"]});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["repo-mcp","dependencies"]);
 expect(w.last()).toMatchObject({stage:"fleet-host",refusal:{code:"stage-held"}});
});

test("a failed held stage whose back-off ended is not run again, also in the first turn after a restart",async()=>{
 const w=world({done:without("worker-status"),state:{failure:{stage:"worker-status",digest:digest.digest,attempts:2,exit:1,code:"stage-timeout",atMs:10,nextAttemptMs:20,tail:[]},attempts:2}});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.last().refusal?.code).toBe("stage-held");
});

test("a ready worker whose held stage became stale stays ready and names the hold",async()=>{
 const w=world({done:names,marker:true,sleeps:2});
 const stages=Object.fromEntries(digest.stages.map(row=>[row.name,{digest:row.name==="worker-status"?"c".repeat(64):row.digest,doneMs:1_000_000}]));
 w.ports.state.write({...emptyReadyStateV1(),stages,readyMs:5});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.last()).toMatchObject({state:"ready",ready:true,refreshing:true,stage:"worker-status",refusal:{code:"stage-held"}});
});

test("a green heal claim still runs its own stage while a later stage is held",async()=>{
 const w=world({done:without("worker-status"),heal:true,sleeps:2});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["repo-mcp"]);
});

test("the ports of a real worker carry the declared hold",async()=>{
 const ports=await createReadyPortsV1({root:temp(),environment:{},origin:"g1-m97",group:"g1",say:()=>undefined});
 expect(ports.held).toEqual(P.held);
});
