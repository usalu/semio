import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionTaskResultV1,RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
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
 action(properties:{name:string;value:string}[],salt:string):RemoteExecutionDigestV1{
  const command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties}}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(salt)}));
 }
}

const T="aaaaaaaaaaaaaaaa",host=[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"},{name:"semio-toolchain",value:T},{name:"semio-target",value:"aarch64-apple-darwin"}];
const registration:RemoteExecutionWorkerRegistrationV1={version:1,name:"w",host:"h",platform:"darwin-arm64",properties:host,concurrency:2,sandbox:"isolated-root",runtime:"test",origin:"w",capacity:{cores:8,memoryMegabytes:16384},confinement:"none",network:"unenforced"};
const resultOf=():RemoteExecutionTaskResultV1=>({version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")});
const report=(origin:string,availableMegabytes:number):Parameters<RemoteExecutionSchedulerV1["acceptLoad"]>[0]=>({version:1,origin,platform:{key:`macos-arm64-${T}`,os:"macos",arch:"arm64",toolchain:T,target:"aarch64-apple-darwin"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:8000,load:1,headroom:true,need:{admits:true,availableMegabytes,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]},wallMs:1_000_000,worker:{state:"idle",concurrency:2,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}});
const gate=[...host,{name:"semio-offload",value:"if-idle"},{name:"semio-origin",value:"req"},{name:"semio-need-class",value:"typecheck"},{name:"semio-peak-mb",value:"3600"},{name:"semio-checkout-test",value:"1"}];

const world=()=>{
 let now=1_000_000;const memory=new Memory();
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:600,maximumAttempts:3,defaultActionSeconds:600,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:100000,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now});
 const submit=(salt:string)=>{const rows:RemoteExecutionSnapshotV1[]=[],abort=new AbortController(),done=(async()=>{for await(const row of scheduler.execute({instance:"main",action:memory.action([...gate],salt),skipCacheLookup:false},abort.signal))rows.push(row);})();return {rows,done,abort};};
 return {scheduler,submit,elapse:(seconds:number)=>{now+=seconds*1000;},id:scheduler.register({...registration,properties:[...host,{name:"semio-checkout-test",value:"1"}]}).id};
};
const runOne=async(w:ReturnType<typeof world>,salt:string,seconds:number)=>{
 w.scheduler.acceptLoad(report("w",9000));w.scheduler.acceptLoad(report("req",9000));
 const run=w.submit(salt);await Bun.sleep(20);
 const task=await w.scheduler.poll(w.id,1000,new AbortController().signal);
 w.elapse(seconds);w.scheduler.report(w.id,task.task!.id,resultOf());await run.done;
};

test("a gate action the fleet cannot take now is declined with the milliseconds until a compatible worker is predicted to free the room (the median of the finished runs of its class less the time the running one has run), and with none while too few runs finished to predict",async()=>{
 const w=world();
 await runOne(w,"first",40);await runOne(w,"second",40);
 w.scheduler.acceptLoad(report("w",9000));
 const running=w.submit("running");await Bun.sleep(20);
 const started=await w.scheduler.poll(w.id,1000,new AbortController().signal);expect(started.task).toBeDefined();
 w.elapse(10);
 w.scheduler.acceptLoad(report("w",5200));w.scheduler.acceptLoad(report("req",9000));
 w.scheduler.acceptLoad(report("w",5200));const early=w.submit("early");await early.done;
 expect(early.rows.at(-1)!.outcome!.status.code,"declined").toBe(8);
 expect(early.rows.at(-1)!.outcome!.retryAfterMs,"two finished runs are too few").toBeUndefined();
 w.scheduler.report(w.id,started.task!.id,resultOf());await running.done;
 await runOne(w,"third",40);
 w.scheduler.acceptLoad(report("w",9000));
 const second=w.submit("second-running");await Bun.sleep(20);
 const taken=await w.scheduler.poll(w.id,1000,new AbortController().signal);expect(taken.task).toBeDefined();
 w.elapse(10);
 w.scheduler.acceptLoad(report("w",5200));w.scheduler.acceptLoad(report("req",9000));
 const late=w.submit("late");await late.done;
 expect(late.rows.at(-1)!.outcome!.status.code).toBe(8);
 expect(late.rows.at(-1)!.outcome!.retryAfterMs,"40 s usual less the 10 s the run has run").toBe(30000);
 w.scheduler.report(w.id,taken.task!.id,resultOf());await second.done;
});
