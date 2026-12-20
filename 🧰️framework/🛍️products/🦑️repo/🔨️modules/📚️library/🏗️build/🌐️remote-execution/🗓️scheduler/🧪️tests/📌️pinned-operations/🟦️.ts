/** 📌️ Contract: a remote operation is pinned to one machine and survives what a loaded fleet does to it: its worker leaving the roster queues it for that machine again instead of failing it back (an unpinned one is failed back when no other machine can take it), a worker that runs an action may stay silent for `busyLeaseFactor` leases before it is lost (an idle one for one), and a remote operation outlives its requester for `operationLingerSeconds` where a one-unit offload does not; the outcomes equal an independent Python model.
 * @see ../../🟦️.ts */
import {createHash} from "node:crypto";
import {expect,setDefaultTimeout,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../🚀️offload/📐️policy/🟦️.ts";
import {REMOTE_OPERATION_PROPERTY_V1} from "../../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSchedulerOptionsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

setDefaultTimeout(30_000);
const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
type Property={name:string;value:string};
class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:sha(bytes),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){this.blobs.set(digest.hash,source instanceof Uint8Array?source:new Uint8Array());}
 async readActionResult(){return undefined;}
 async writeActionResult(){}
 action(salt:string,properties:readonly Property[]):RemoteExecutionDigestV1{
  const command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties:[...properties]}}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(salt)}));
 }
}
const pin=OFFLOAD_POLICY_V1.property.pin,op:Property={name:REMOTE_OPERATION_PROPERTY_V1,value:"cargo"};
const profile=(name:string,properties:readonly Property[]=[]):RemoteExecutionWorkerRegistrationV1=>({version:1,name,host:"h",platform:"darwin-arm64",properties,concurrency:2,sandbox:"isolated-root",runtime:"test",confinement:"full",network:"denied",origin:"o-"+name,startedMs:1} as unknown as RemoteExecutionWorkerRegistrationV1);
const world=(lingerSeconds=30)=>{
 let now=1_000_000;const memory=new Memory();
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:600,lingerSeconds,operationLingerSeconds:vectors.operationLingerSeconds,busyLeaseFactor:vectors.busyLeaseFactor,leaseSeconds:vectors.leaseSeconds,maximumAttempts:5,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,resumeGraceSeconds:60,now:()=>now} as RemoteExecutionSchedulerOptionsV1);
 return {memory,scheduler,advance:(seconds:number)=>{now+=seconds*1000;scheduler.sweep();}};
};
const polled=async(scheduler:RemoteExecutionSchedulerV1,id:string,milliseconds=100)=>scheduler.poll(id,milliseconds,new AbortController().signal);
const listen=(stream:AsyncGenerator<unknown>|undefined,signal:AbortSignal)=>{void (async()=>{for await(const _ of stream!){}})().catch(()=>undefined);void signal;};

type Scenario=typeof vectors.scenarios[number];
const run=async(scenario:Scenario):Promise<Record<string,unknown>>=>{
 const w=world(scenario.kind==="linger"?0:30);
 try{
  if(scenario.kind==="pinned"){
   const pinned=scenario.pinned===true,properties:Property[]=[{name:"semio-origin",value:"o-requester"},{name:REMOTE_OPERATION_PROPERTY_V1,value:"cargo"},...pinned?[{name:pin,value:"o-home"}]:[]];
   const action=w.memory.action("op",properties),abort=new AbortController(),stream=w.scheduler.execute({instance:"main",action,skipCacheLookup:false},abort.signal);
   let last="";void (async()=>{for await(const snapshot of stream)last=snapshot.stage+(snapshot.outcome?.status.code?`:${snapshot.outcome.status.code}`:"");})();
   const home=w.scheduler.register(profile("home",[op,...pinned?[{name:pin,value:"o-home"}]:[]]));await Bun.sleep(30);
   const task=(await polled(w.scheduler,home.id)).task;expect(task?.action.hash).toBe(action.hash);
   w.scheduler.deregister(home.id);await Bun.sleep(30);
   const after=last.startsWith("COMPLETED")?"failed":"queued";
   if(!pinned){abort.abort();return {after,again:"none"};}
   let again="waiting";
   if(scenario.returns===true){const back=w.scheduler.register(profile("home",[op,{name:pin,value:"o-home"}]));again=(await polled(w.scheduler,back.id,300)).task?.action.hash===action.hash?"taken":"waiting";}
   else{const other=w.scheduler.register(profile("other",[op]));again=(await polled(w.scheduler,other.id,200)).task?.action.hash===action.hash?"taken":"waiting";}
   abort.abort();return {after,again};
  }
  if(scenario.kind==="lease"){
   const action=w.memory.action("lease",[]),abort=new AbortController();
   const worker=w.scheduler.register(profile("home"));
   if(scenario.running===true){listen(w.scheduler.execute({instance:"main",action,skipCacheLookup:false},abort.signal),abort.signal);await Bun.sleep(30);expect((await polled(w.scheduler,worker.id)).task?.action.hash).toBe(action.hash);}
   w.advance(scenario.silentSeconds!);
   const lost=!w.scheduler.status().workers.some(row=>row.name==="home");
   abort.abort();return {lost};
  }
  const properties:Property[]=scenario.operation===true?[{name:REMOTE_OPERATION_PROPERTY_V1,value:"cargo"}]:[],action=w.memory.action("linger",properties),abort=new AbortController();
  const worker=w.scheduler.register(profile("home",properties));
  listen(w.scheduler.execute({instance:"main",action,skipCacheLookup:false},abort.signal),abort.signal);await Bun.sleep(30);
  expect((await polled(w.scheduler,worker.id)).task?.action.hash).toBe(action.hash);
  abort.abort();await Bun.sleep(scenario.afterMilliseconds!);
  return {cancelled:w.scheduler.status().counters.cancelledExecuting>0};
 }finally{w.scheduler.close();}
};

test.skipIf(!python)("pinned operations, busy leases and operation lingering equal the independent model for every scenario",async()=>{
 const child=Bun.spawn([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe"}),expected=JSON.parse(await new Response(child.stdout).text()) as Record<string,unknown>[];
 for(const [index,scenario] of vectors.scenarios.entries())expect(await run(scenario),scenario.id).toEqual(expected[index]!);
});
