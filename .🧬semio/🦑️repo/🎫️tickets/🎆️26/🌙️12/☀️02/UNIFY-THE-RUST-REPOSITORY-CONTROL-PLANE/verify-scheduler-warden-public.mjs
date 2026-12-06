/** 🧯 Independent public scheduler Warden shedding differential in private stores. */
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import Ajv from "ajv";
const W=process.cwd(),T=import.meta.dir,G=join(T,"🗑️generated"),base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler",warden="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden";
const load=p=>import(pathToFileURL(join(W,p)).href),defs=await load(base+"/🟦️.ts"),store=await load(base+"/💾️store/🟦️.ts"),wd=await load(warden+"/🟦️.ts"),wm=await load(warden+"/🔁️loop/🟦️.ts"),wp=await load(warden+"/📖️process/🟦️.ts");
const v=JSON.parse(readFileSync(join(T,"scheduler-warden-cases.json"),"utf8")),schema=JSON.parse(readFileSync(join(W,warden,"🧬️schema/🔣️.json"),"utf8"));
const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/State"});
const [old,newer]=process.argv.slice(2).map(path=>resolve(path));if(!old||!newer)throw Error("usage: verify-scheduler-warden-public.mjs OLD NEW");
const hash=p=>createHash("sha256").update(readFileSync(p)).digest("hex"),hashes=[hash(old),hash(newer)],out=[];
const oldRoot=process.env.SEMIO_PROOF_OLD_ROOT?resolve(process.env.SEMIO_PROOF_OLD_ROOT):W;
const materialPaths=["🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json",base+"/🧬️schema/🔣️.json","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"];
const materials=Object.fromEntries([oldRoot,W].flatMap(root=>materialPaths.map(path=>[join(root,path),hash(join(root,path))])));
for(const [binary,root] of [[old,oldRoot],[newer,W]])for(const path of materialPaths.slice(0,2))if(!readFileSync(binary).includes(readFileSync(join(root,path))))throw Error("schema not embedded in subject: "+path);const temp=mkdtempSync(join(G,"warden-scheduler-"));
try{
 for(const row of v.cases){
  const now=Date.now(),start=wp.wardenProcessStartV1(process.pid);if(!start)throw Error("live runner identity unavailable");
  const request=id=>({id,agent:id,workspace:W,class:"compile",priority:"agent",depth:0,key:id,weight:1,estimate:{class:"fixture",floorMegabytes:1,limitMegabytes:1},process:{pid:process.pid,start}});
  const state=defs.emptySchedulerStateV1();for(const id of ["running-a","queued-b"])defs.applySchedulerEventV1(defs.SCHEDULER_POLICY_V1,state,{type:"submitted",at:now,jobId:id,request:request(id)});
  defs.applySchedulerEventV1(defs.SCHEDULER_POLICY_V1,state,{type:"started",at:now,jobId:"running-a",runner:"running-a",reserveMegabytes:1});
  const host={totalMegabytes:16384,availableMegabytes:8000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:0,swapVolumeFreeMegabytes:0};
  const observation={version:1,atMs:row.stale?now-120000:now,pid:process.pid,mode:"enforce",code:"fixture",host,level:row.level,hold:row.hold,guardMegabytes:1,dangerMegabytes:1,resumeMegabytes:1,swapRoomMegabytes:null,headroomMegabytes:null,headroomGuardMegabytes:1,headroomDangerMegabytes:1,subjects:{count:0,megabytes:0,byKind:{}},suspended:row.suspended?[{id:"fixture",pid:process.pid,start,kind:"fixture",sinceMs:now}]:[],counters:{suspended:0,resumed:0,cancelled:0,ticks:1},lastAlarms:[],overhead:{tickMillisecondsP50:0,tickMillisecondsP95:0,cpuBasisPoints:0,residentMegabytes:1}};
  if(!validate(observation))throw Error(JSON.stringify(validate.errors));
  for(const [kind,binary] of [["reference",null],...(process.env.SEMIO_PROOF_SKIP_OLD==="1"?[]:[["old",old]]),["new",newer]]){
   const dir=join(temp,row.name+"-"+kind),scheduler=join(dir,"scheduler"),cap=join(dir,"capacity"),watch=join(cap,"warden");mkdirSync(scheduler,{recursive:true});mkdirSync(watch,{recursive:true});writeFileSync(join(scheduler,"state.json"),JSON.stringify({n:0,state}));writeFileSync(join(watch,"state.json"),JSON.stringify(observation));
   process.env.SEMIO_SCHEDULER_DIRECTORY=scheduler;process.env.SEMIO_HOST_CAPACITY_DIRECTORY=cap;delete process.env.SEMIO_SCHEDULED_JOB;delete process.env.SEMIO_RUN_ID;delete process.env.SEMIO_RUN_DIRECTORY;process.env.SEMIO_REPO_PROFILE="1";
   const actual=wm.readHostWardenStateV1(cap);const shedding=wd.hostWardenSheddingV1(wd.HOST_WARDEN_POLICY_V1,actual,Date.now());if(shedding===row.starts)throw Error("Warden oracle mismatch "+row.name);
   if(binary){const cut=kind==="old"&&process.env.SEMIO_PROOF_OLD_ROOT?resolve(process.env.SEMIO_PROOF_OLD_ROOT):W;const env={...process.env,SEMIO_WORKSPACE_ROOT:cut,REPO_ROOT:cut};delete env.SEMIO_REPO_SEAL;const run=spawnSync(binary,["--lang=en","scheduler","cancel","unrelated-ticket"],{cwd:cut,env,encoding:"utf8",timeout:45000});if(!run.stderr.includes("scheduler::try_run"))throw Error(JSON.stringify({kind,row:row.name,reason:"native scheduler unobserved",stderr:run.stderr}));if(run.status!==1)throw Error(JSON.stringify({kind,row:row.name,status:run.status,stderr:run.stderr,stdout:run.stdout}));}
   else{const current=store.createFileSchedulerStoreV1(scheduler,defs.SCHEDULER_POLICY_V1);await current.transact(()=>({events:[],result:false}),undefined,"cancel");}
   const log=join(scheduler,"log.ndjson"),text=existsSync(log)?readFileSync(log,"utf8"):"";const events=text.trim().split("\n").filter(Boolean).map(line=>JSON.parse(line).e);const started=events.some(e=>e.type==="started"&&e.jobId==="queued-b");
   out.push({case:row.name,kind,started,expected:row.starts,eventTypes:events.map(e=>e.type)});
   if(kind!=="old"&&started!==row.starts)throw Error(JSON.stringify(out));
  }
 }
 if(process.env.SEMIO_PROOF_SKIP_OLD!=="1"&&!out.some(x=>x.kind==="old"&&x.case==="fresh-danger"&&x.started))throw Error("predecessor did not reproduce: "+JSON.stringify(out));
 for(const [path,digest] of Object.entries(materials))if(hash(path)!==digest)throw Error("input changed: "+path);console.log(JSON.stringify({version:1,subjects:hashes,materials,results:out}));
}finally{rmSync(temp,{recursive:true,force:true});}
