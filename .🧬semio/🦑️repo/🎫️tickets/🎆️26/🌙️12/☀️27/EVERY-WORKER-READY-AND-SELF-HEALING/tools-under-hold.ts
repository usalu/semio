/** 🔬️ Asks live's readiness loop which stages it starts when `tools` is stale, with and without the hold on `native`, for a worker whose `native` is stale or current. Fake ports and a scratch folder only; starts no stage. */
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
const R=process.argv[2]!,scratch=process.argv[3]!;
const ready=await import(join(R,"🟦️.ts"));
for(const held of [true,false])for(const native of ["stale","current"])for(const others of ["tools","all"]){
 const directory=mkdtempSync(join(scratch,"hold-")),start=1_000_000_000,digest=ready.readyDigestsV1({platform:"darwin",hash:()=>"b".repeat(64)}),runs:string[]=[],controller=new AbortController();let now=start,last:any={};
 const stale=(name:string)=>name==="native"?native==="stale":others==="tools"?name==="tools":["repo-mcp","tools","workspace"].includes(name);
 let state={...ready.emptyReadyStateV1(),readyMs:start-1,stages:Object.fromEntries(digest.stages.map((stage:any)=>[stage.name,{digest:stale(stage.name)?"old":stage.digest,doneMs:start-1000}]))};
 await ready.runReadyV1({server:false,now:()=>now,jitter:0,cores:10,
  sleep:async(ms:number)=>{now+=ms;await new Promise<void>(done=>setImmediate(done));if(now-start>6*3600_000)controller.abort();},
  digests:async()=>digest,state:{read:()=>structuredClone(state),write:(next:any)=>{state=structuredClone(next);}},marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,human:()=>false,
  lease:ready.createReadyLeaseV1({directory,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  holds:()=>held?["native","fleet-host","worker-status"].map(stage=>({stage,state:"held",code:"held",reason:"grant",en:"grant",de:"Berechtigung"})):[],
  probes:()=>({repo:null,toolchain:null,workspace:null,dependencies:null}),
  run:async(stage:any)=>{runs.push(stage.name);now+=60_000;if(runs.length>6)controller.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:1,tail:[]};},
  status:{update:(patch:any)=>{last={...last,...patch};}},say:()=>{}},controller.signal);
 console.log(`native ${held?"HELD":"free"} and ${native}, stale besides: ${others} -> starts [${runs.join(", ")}] state ${last.state} skipped ${last.degraded?.skippedStages??"-"}`);
 rmSync(directory,{recursive:true,force:true});
}
process.exit(0);
