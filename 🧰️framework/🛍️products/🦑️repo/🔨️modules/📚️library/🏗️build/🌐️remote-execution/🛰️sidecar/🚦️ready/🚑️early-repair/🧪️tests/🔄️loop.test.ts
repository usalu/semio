/** 🔄️ Contract: a held worker whose dependencies are missing runs their stage although files still wait, after the declared time and never twice at once; a failure of such a run is none of the machine, a lock file that arrives later makes the stage run again and withholds until then, ready.json says what the worker waits for, and every record the loop writes is accepted by the schema that processes without this change know. Time is driven.
 * @see ../🟦️.ts @see ../🧪️vectors.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_STAGES_V1 as STAGES,createReadyLeaseV1,createReadyStatusV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";
import vectors from "../🧪️vectors.json" with {type:"json"};
import published from "./🧫️status-schema.json" with {type:"json"};

const accepts=new Ajv({strict:false}).compile({definitions:published.definitions,$ref:"#/definitions/Status"});
const WAITS:Readonly<Record<string,string>>={"replica-catching-up":"files of the sync","replica-stalled":"it waits: ","memory-low":"it waits: "};

type CaseV1=Readonly<{name:string;backlog:readonly (readonly [number,number|null])[];lock?:readonly (readonly [number,string])[];exits?:readonly number[];sound?:boolean;stalled?:boolean;memory?:boolean;runs:readonly number[];waits:string;codes?:readonly string[];unproven?:boolean;restartMinutes?:number;offMinutes?:number;horizonMinutes?:number;busyUntil?:number;keptMinutes?:readonly number[]}>;
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const MINUTE=60_000,HORIZON=90;

for(const row of vectors.loop as unknown as readonly CaseV1[])test(row.name,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"ready-early-repair-"));scratch.push(directory);
 const start=1_000_000_000,runs:number[]=[],records:Partial<ReadyStatusV1>[]=[],codes:string[]=[],changed=new Set<number>();
 let controller=new AbortController(),restartAt=row.restartMinutes??Infinity,asked=false,now=start,lock="a",proven=false,active=0,most=0,doc:Partial<ReadyStatusV1>={};
 const digest=()=>readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?lock.repeat(64).slice(0,64):"b".repeat(64)});
 const minutes=()=>(now-start)/MINUTE,waiting=()=>row.backlog.filter(([from])=>minutes()>=from).at(-1)![1];
 const change=(index:number)=>{changed.add(index);lock+="c";lock=lock.slice(-1).repeat(index+1)+"d";};
 let state:ReadyLocalStateV1={...emptyReadyStateV1(),readyMs:start-1,stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:stage.name==="native"||stage.name==="dependencies"?"old":digest().stages.find(found=>found.name===stage.name)!.digest,doneMs:start-1000}])),...row.keptMinutes===undefined?{}:{waiting:{stage:"dependencies",sinceMs:start+row.keptMinutes[0]!*MINUTE,seenMs:start+row.keptMinutes[1]!*MINUTE}}};
 const written:unknown[]=[],refused:string[]=[],writer=createReadyStatusV1({store:"/s",origin:"g1-m18",platform:"linux",now:()=>now,writer:{write:(_file:string,text:string)=>{written.push(JSON.parse(text));}} as never});
 const ports:ReadyPortsV1={
  server:false,now:()=>now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{now+=Math.min(milliseconds,MINUTE-(now-start)%MINUTE);await new Promise<void>(done=>setImmediate(done));if(minutes()>=(row.horizonMinutes??HORIZON)||minutes()>=restartAt||signal.aborted)controller.abort();},
  digests:async()=>{(row.lock??[]).forEach(([at,when],index)=>{if(when==="after"&&!changed.has(index)&&minutes()>=at)change(index);});return digest();},
  state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
  marker:{exists:()=>true,write:()=>{}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:row.memory===false?100:8192,ok:row.memory!==false,heldByWarden:row.memory===false}),
  holds:()=>[{stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"}],
  probes:()=>{if(!asked){asked=true;return undefined;}return{repo:null,toolchain:null,workspace:null,dependencies:row.sound===true||proven?null:"missing"};},
  offered:()=>["graph","tools","doctor","leases","cache","typecheck","test","cargo","clean","run"],
  replicaBacklog:waiting,
  replicaStalled:()=>row.stalled===true?{events:waiting()??0,minutes:15}:null,
  run:async stage=>{
   expect(stage.name).toBe("dependencies");most=Math.max(most,++active);
   const busy=minutes()<(row.busyUntil??0),exit=busy?1:row.exits?.[runs.length]??0;
   runs.push(Math.round(minutes()));
   (row.lock??[]).forEach(([at,when],index)=>{if(when==="during"&&!changed.has(index)&&runs.at(-1)!>=at)change(index);});
   await new Promise<void>(done=>setImmediate(done));active--;
   if(exit===0)proven=true;
   return{exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:512,tail:exit===0?[]:[busy?"partition in use, try again in 10 minutes":"error: could not install"]};
  },
  status:{update:patch=>{writer.update(patch);if(!accepts(writer.current()))refused.push(JSON.stringify(accepts.errors));doc={...doc,...patch};records.push({...doc,updatedMs:minutes()});if(state.failure!==null&&!codes.includes(state.failure.code)){codes.push(state.failure.code);expect(state.attempts).toBe(state.failure.code==="source-in-flux"?0:1);}}},say:()=>{},
 };
 while(minutes()<(row.horizonMinutes??HORIZON)){
  controller=new AbortController();asked=false;
  await runReadyV1(ports,controller.signal);
  if(row.restartMinutes===undefined)break;
  now+=(row.offMinutes??0)*MINUTE;restartAt=minutes()+row.restartMinutes;
 }
 expect(runs.length,JSON.stringify(runs)).toBe(row.runs.length);
 row.runs.forEach((at,index)=>{expect(runs[index]!-at,JSON.stringify(runs)).toBeGreaterThanOrEqual(0);expect(runs[index]!-at,JSON.stringify(runs)).toBeLessThanOrEqual(1);});
 expect(most).toBeLessThanOrEqual(1);
 expect(records.map(record=>record.ready).filter(ready=>ready===false)).toEqual([]);
 writer.flush();
 expect(refused).toEqual([]);
 expect(written.length).toBeGreaterThan(0);
 for(const record of written){expect(accepts(record),JSON.stringify(accepts.errors)).toBe(true);expect((record as ReadyStatusV1).refusal?.code).not.toBe("status-invalid");}
 if(row.keptMinutes===undefined||row.runs[0]!>2)expect(records.some(record=>record.reason?.en.includes(WAITS[row.waits]!)),"the record says what it waits for").toBe(true);
 expect(codes).toEqual([...row.codes??[]]);
 if(row.unproven===true){
  const arrived=row.lock![0]![0],again=runs[1]!;
  const between=records.filter(record=>record.updatedMs!>arrived&&record.updatedMs!<again);
  expect(between.length).toBeGreaterThan(0);
  for(const record of between)expect(record.degraded?.capabilitiesWithheld).toContain("graph");
 }
});

test("a restarted role adopts the early run in flight, starts no second one, and its failure counts as moving sources",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"ready-early-adopt-"));scratch.push(directory);
 const start=1_000_000_000,digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)});
 let now=start,flight:string|undefined,launches=0,calls=0;
 let state:ReadyLocalStateV1={...emptyReadyStateV1(),readyMs:start-1,stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:stage.name==="native"||stage.name==="dependencies"?"old":digest.stages.find(found=>found.name===stage.name)!.digest,doneMs:start-1000}]))};
 const role=async()=>{
  const controller=new AbortController();
  await runReadyV1({
   server:false,now:()=>now,jitter:0,cores:4,
   sleep:async(milliseconds,signal)=>{now+=milliseconds;await new Promise<void>(done=>setImmediate(done));if(calls===2||now-start>40*MINUTE||signal.aborted)controller.abort();},
   digests:async()=>digest,state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
   marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,human:()=>false,
   lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
   holds:()=>[{stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"}],
   probes:()=>({repo:null,toolchain:null,workspace:null,dependencies:"missing"}),replicaBacklog:()=>156,inflight:()=>flight,
   run:async()=>{const adopted=flight!==undefined;calls++;if(!adopted)launches++;flight=adopted?undefined:"dependencies";if(!adopted)controller.abort();return{exit:adopted?1:null,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:!adopted,startedMs:now,peakMegabytes:1,tail:["error: could not install"]};},
   status:{update:()=>{}},say:()=>{},
  },controller.signal);
 };
 await role();
 expect([calls,launches,flight,state.early]).toEqual([1,1,"dependencies","dependencies"]);
 await role();
 expect([calls,launches,flight]).toEqual([2,1,undefined]);
 expect(state.failure).toMatchObject({stage:"dependencies",code:"source-in-flux",attempts:0});
});
