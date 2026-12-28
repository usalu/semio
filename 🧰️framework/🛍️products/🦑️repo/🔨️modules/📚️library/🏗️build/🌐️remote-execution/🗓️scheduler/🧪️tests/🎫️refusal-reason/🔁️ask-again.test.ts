/** 🔁️ Contract: a queued job whose workers refuse for momentary reasons is never given up while a compatible worker is left: each is asked again after a doubling, bounded pause or as soon as its code generation changed, the number of questions stays within the bound, and the job runs on the first worker that caught up. Injected clock; equals an independent Python model.
 * @see ./🔁️ask-again.py, ../../🟦️.ts */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../🟦️.ts";
import fixture from "./🔁️ask-again.json" with {type:"json"};

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;

test("momentary refusals are asked again within a small bound until a worker catches up or the requester leaves",async()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./🔁️ask-again.py",import.meta.url)),fileURLToPath(new URL("./🔁️ask-again.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const expected=JSON.parse(done.stdout) as {asked:Record<string,number[]>;started:number|null;bound:number}[];
 for(const [at,row] of fixture.cases.entries()){
  let now=0;
  const scheduler=new RemoteExecutionSchedulerV1({content,unmatchedSeconds:30,lingerSeconds:0.01,leaseSeconds:100000,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:100000,refusalCooldownSeconds:2,replicaWaitSeconds:fixture.replicaWaitSeconds,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now*1000});
  const report=(origin:string,code:string)=>scheduler.acceptLoad({version:1,origin,code,platform:{key:"k",os:"macos",arch:"arm64",toolchain:"a".repeat(16),target:"t"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:8000,load:1,headroom:true,wallMs:0,worker:{state:"idle",concurrency:2,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}} as never);
  const ids=new Map(fixture.workers.map(origin=>{report(origin,"old");return[origin,scheduler.register({version:1,name:origin,origin,properties:[],concurrency:2,sandbox:"isolated-root",confinement:"none",network:"unenforced"} as never).id];}));
  const command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["t",String(at)]}));
  const action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:sha(new Uint8Array()),size_bytes:0},do_not_cache:true,platform:{properties:[{name:"semio-offload",value:"queue"},{name:"semio-origin",value:"requester"}]}}));
  const requester=new AbortController(),rows:RemoteExecutionSnapshotV1[]=[],watching=(async()=>{for await(const snapshot of scheduler.execute({instance:"main",action,skipCacheLookup:false},requester.signal))rows.push(snapshot);})();
  await Bun.sleep(10);
  const asked=Object.fromEntries(fixture.workers.map(origin=>[origin,[] as number[]]));
  let started:number|null=null;
  try{
   for(;now<row.budgetSeconds&&started===null;now+=fixture.stepSeconds){
    for(const [origin,id] of ids){
     const caught=origin===row.catchesUp&&now>=row.afterSeconds!;
     if("promoted" in row&&caught)report(origin,"new");
     const {task}=await scheduler.poll(id,0,new AbortController().signal);
     if(!task)continue;
     asked[origin]!.push(now);
     if(caught){started=now;break;}
     scheduler.report(id,task.id,{version:1,outcome:"refused",refusal:row.cause as never,status:{code:8,message:"not yet"},actionResult:null});
    }
   }
   const label=row.name;
   expect({asked,started},label).toEqual({asked:expected[at]!.asked,started:expected[at]!.started});
   for(const times of Object.values(asked))expect(times.length,label).toBeLessThanOrEqual(expected[at]!.bound);
   await Bun.sleep(10);
   expect(rows.at(-1)?.stage,label).toBe(started===null?"QUEUED":"EXECUTING");
   if(started===null)expect(rows.at(-1)?.refusals?.map(refusal=>`${refusal.worker} ${refusal.predicate}`).sort(),label).toEqual(fixture.workers.map(origin=>`${origin} ${row.cause}`));
  }finally{requester.abort();await watching;scheduler.close();}
 }
},60_000);
