/** ⏸️ Contract of the loop: a stage that fails again on the same text waits for that text, and runs at the next poll once the named file or the installed implementation changes.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyCombineDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const START=1_000_000_000,MINUTE=60_000,HOUR=60*MINUTE,POLL=2*MINUTE;
const FAULT="error: failed to load manifest for workspace member `/checkout/lib/absent`";
const MISSING=["error: failed to load manifest for workspace member `/checkout/lib/member`","Caused by:","  failed to read `/checkout/🧰️framework/👷️jobs/📦️packages/🦀️rust/Cargo.toml`","Caused by:","  No such file or directory (os error 2)"],MANIFEST="🧰️framework/👷️jobs/📦️packages/🦀️rust/Cargo.toml";
const BROKEN=["error: failed to parse manifest at `/checkout/lib/broken/Cargo.toml`","Caused by:","  TOML parse error at line 3, column 1"];

/** 🌍️ A worker whose `workspace` stage already failed at the longest back-off, with a record of today's shape (no `repeat`). */
async function world(input:Readonly<{hours:number;appearsAt?:number;promotedAt?:number;personAt?:number;paused?:boolean;fault?:readonly string[];file?:string;present?:string;due?:boolean}>){
 const fault=input.fault??[FAULT],file=input.file??"lib/absent/Cargo.toml";
 const directory=mkdtempSync(join(tmpdir(),"repeat-pause-loop-"));scratch.push(directory);
 const digests=readyCombineDigestsV1(STAGES.map(stage=>({name:stage.name,digest:`${stage.name}-0`})));
 const controller=new AbortController(),runs:number[]=[],updates:Partial<ReadyStatusV1>[]=[],said:string[]=[];
 let now=START,healed=false,state:ReadyLocalStateV1={...emptyReadyStateV1(),readyMs:START-1,attempts:9,
  stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:stage.name==="workspace"?"old":`${stage.name}-0`,doneMs:START-1000,generation:"g1"}])),
  failure:{digest:digests.digest,stage:"workspace",stageDigest:"workspace-0",attempts:9,exit:1,code:"stage-failed",atMs:START,nextAttemptMs:input.due?START:START+20*MINUTE,tail:input.due?["error: an older cause"]:[...fault],...input.paused?{nextAttemptMs:START+3*HOUR,repeat:{count:5,summary:"older",watched:[],implementation:"g1+a",dueMs:START}}:{}}};
 const appeared=()=>input.appearsAt!==undefined&&now>=START+input.appearsAt;
 const ports={
  server:false,now:()=>now,jitter:0,cores:4,root:"/checkout",
  sleep:async(milliseconds:number)=>{now+=Math.max(1,milliseconds);await new Promise<void>(done=>setTimeout(done,0));if(healed||now-START>input.hours*HOUR)controller.abort();},
  digests:async()=>digests,
  state:{read:()=>structuredClone(state),write:(next:ReadyLocalStateV1)=>{state=structuredClone(next);}},
  marker:{exists:()=>true,write:()=>undefined},repoPresent:()=>true,human:()=>input.personAt!==undefined&&now>=START+input.personAt&&now<START+input.personAt+5*MINUTE,generation:()=>"g1",
  fileAge:()=>null,fileStamp:(asked:string)=>asked===input.present?{size:10,modifiedMs:START-HOUR}:appeared()&&asked===file?{size:10,modifiedMs:START+input.appearsAt!}:null,
  implementation:()=>input.promotedAt!==undefined&&now>=START+input.promotedAt?"g1+b":"g1+a",
  lease:createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  run:async()=>{
   runs.push(now-START);
   const failing=!appeared();
   healed=!failing;
   return{exit:failing?1:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:512,tail:failing?[...fault]:[]};
  },
  status:{update:(patch:Partial<ReadyStatusV1>)=>{updates.push(patch);}},say:(line:string)=>{said.push(line);},
 } satisfies ReadyPortsV1&Record<string,unknown>;
 await runReadyV1(ports,controller.signal);
 return{runs,updates,said,state:()=>state};
}

test("the same fault runs at most 6 times in 12 h instead of 36",async()=>{
 const w=await world({hours:12});
 expect(w.runs.length).toBeLessThanOrEqual(6);
 expect(w.runs.length).toBeGreaterThanOrEqual(5);
 w.runs.slice(1).forEach((at,index)=>expect(at-w.runs[index]!).toBeLessThanOrEqual(4*HOUR+POLL));
},60_000);

test("the named file appears and the next run starts at the next poll",async()=>{
 const appearsAt=107*MINUTE,w=await world({hours:12,appearsAt});
 const next=w.runs.find(at=>at>=appearsAt)!;
 expect(next-appearsAt).toBeLessThanOrEqual(POLL);
 expect(w.state().failure).toBeNull();
},60_000);

test("another installed implementation ends the pause at the next poll",async()=>{
 const promotedAt=107*MINUTE,w=await world({hours:3,promotedAt});
 expect(w.runs.find(at=>at>=promotedAt)!-promotedAt).toBeLessThanOrEqual(POLL);
},60_000);

test("the published record says in English and German which cause, how often, what it waits for and the latest time, and stays ready",async()=>{
 const w=await world({hours:2});
 const record=w.updates.map(update=>update.degraded).find(row=>row?.en.includes(" 4 times in a row"))!;
 expect(record).toBeDefined();
 for(const text of [record.en,record.de])for(const part of ["workspace","failed to load manifest","lib/absent/Cargo.toml",new Date(START+160*MINUTE).toISOString()])expect(text).toContain(part);
 expect(w.updates.filter(update=>update.ready===false)).toEqual([]);
 expect(w.updates.filter(update=>update.ready===true&&update.refusal!=null)).toEqual([]);
},60_000);

test("a restart of the readiness role starts a paused stage at once",async()=>{
 const w=await world({hours:1,paused:true});
 expect(w.runs[0]).toBe(0);
},60_000);

test("a person who runs the setup ends the pause",async()=>{
 const personAt=107*MINUTE,w=await world({hours:3,personAt});
 const next=w.runs.find(at=>at>=personAt)!;
 expect(next-personAt).toBeLessThanOrEqual(5*MINUTE+2*POLL);
},60_000);

test("a missing file that arrives after the first failure starts the stage at the next poll, and the status names it",async()=>{
 const appearsAt=5*MINUTE,w=await world({hours:2,appearsAt,fault:MISSING,file:MANIFEST,present:"lib/member/Cargo.toml",due:true});
 expect(w.runs.length).toBe(2);
 expect(w.runs[1]!).toBeGreaterThanOrEqual(appearsAt);
 expect(w.runs[1]!-appearsAt).toBeLessThanOrEqual(POLL);
 const record=w.updates.map(update=>update.degraded).find(row=>row?.en.includes("as soon as a missing file is there"))!;
 for(const text of [record.en,record.de])for(const part of ["workspace",MANIFEST,new Date(START+20*MINUTE).toISOString()])expect(text).toContain(part);
 expect(record.en).not.toContain("lib/member");
},60_000);

test("a missing file that never arrives keeps the ordinary back-off as the upper bound",async()=>{
 const w=await world({hours:1,fault:MISSING,file:MANIFEST,present:"lib/member/Cargo.toml",due:true});
 expect(w.runs[1]!).toBeGreaterThanOrEqual(20*MINUTE);
 expect(w.runs[1]!).toBeLessThanOrEqual(20*MINUTE+POLL);
},60_000);

test("a manifest that exists but does not parse is not waited for",async()=>{
 const w=await world({hours:1,fault:BROKEN,file:"lib/broken/Cargo.toml",present:"lib/broken/Cargo.toml",due:true});
 expect(w.runs[1]!).toBeGreaterThanOrEqual(20*MINUTE);
 expect(w.updates.some(update=>update.degraded?.en.includes("as soon as a missing file")===true)).toBe(false);
},60_000);
