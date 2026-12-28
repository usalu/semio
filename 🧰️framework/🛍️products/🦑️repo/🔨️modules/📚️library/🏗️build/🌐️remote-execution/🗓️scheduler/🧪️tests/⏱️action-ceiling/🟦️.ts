/** ⏱️ Contract: an operation or a test file runs for the seconds its requester was admitted for, every other action keeps the server's limit, and a long budget never keeps a silent machine: it is lost after its busy lease; the seconds equal an independent model.
 * @see ../../🟦️.ts */
import {createHash} from "node:crypto";
import {expect,setDefaultTimeout,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {readRemoteExecutionPolicyV1,type RemoteExecutionDigestV1,type RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import {checkoutTestPlatformV1,CHECKOUT_TEST_POLICY_V1} from "../../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {remoteBudgetV1,remoteOperationTableV1,REMOTE_OPERATION_PROPERTY_V1} from "../../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import {RemoteExecutionSchedulerV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

setDefaultTimeout(30_000);
const python=testPythonV1(),build=join(import.meta.dir,"../../../.."),server=readRemoteExecutionPolicyV1().server,sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
type Property={name:string;value:string};
type Case={id:string;kind:string;operation?:string;declaredSeconds?:number;seconds?:number|null};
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
}
const requested=(row:Case):{seconds:number|null;properties:readonly Property[]}=>{
 if(row.kind==="unit")return {seconds:row.seconds??null,properties:[]};
 const carried=checkoutTestPlatformV1([],undefined);
 if(row.kind==="checkout-test")return {seconds:row.seconds!,properties:carried};
 const operation=remoteOperationTableV1().get(row.operation!)!,budget=remoteBudgetV1(operation,{seconds:row.declaredSeconds!,memoryMegabytes:1024});
 return {seconds:budget.seconds+CHECKOUT_TEST_POLICY_V1.timeouts.marginSeconds,properties:[...carried,{name:REMOTE_OPERATION_PROPERTY_V1,value:operation.spec.capability}].sort((left,right)=>left.name<right.name?-1:1)};
};
const assigned=async(row:Case)=>{
 let now=1_000_000;
 const memory=new Memory(),{seconds,properties}=requested(row);
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:600,lingerSeconds:30,leaseSeconds:server.leaseSeconds,busyLeaseFactor:server.busyLeaseFactor,maximumAttempts:2,defaultActionSeconds:server.defaultActionSeconds,maximumActionSeconds:server.maximumActionSeconds,maximumQueued:100,heartbeatSeconds:5,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now});
 const command=memory.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties:[...properties]}}));
 const action=memory.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(row.id),...seconds===null?{}:{timeout:{seconds}}}));
 const abort=new AbortController();
 void (async()=>{for await(const _ of scheduler.execute({instance:"main",action,skipCacheLookup:false},abort.signal)){}})().catch(()=>undefined);
 const worker=scheduler.register({version:1,name:"home",host:"h",platform:"darwin-arm64",properties:[...properties],concurrency:2,sandbox:"isolated-root",runtime:"test",confinement:"full",network:"denied",origin:"o-home",startedMs:1} as unknown as RemoteExecutionWorkerRegistrationV1);
 await Bun.sleep(30);
 const task=(await scheduler.poll(worker.id,200,new AbortController().signal)).task!;
 return {scheduler,worker,task,advance:(elapsed:number)=>{now+=elapsed*1000;scheduler.sweep();},close:()=>{abort.abort();scheduler.close();}};
};

test.skipIf(!python)("every action is assigned with the seconds of the independent model",async()=>{
 const child=Bun.spawn([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify({vectors,build:join(build,"🔣️policy.json"),catalogue:join(build,"⚙️operations/🔣️catalog.json"),operations:join(build,"🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json")})),stdout:"pipe"}),expected=JSON.parse(await new Response(child.stdout).text()) as number[];
 expect(expected.length).toBe(vectors.cases.length);
 for(const [index,row] of (vectors.cases as readonly Case[]).entries()){
  const run=await assigned(row);
  try{expect(run.task.timeoutSeconds,row.id).toBe(expected[index]!);}finally{run.close();}
 }
});

test("an operation that still beats runs past the server limit, one whose machine falls silent is lost after the busy lease",async()=>{
 const row={id:"silent",kind:"operation",...vectors.silent},lease=server.leaseSeconds*server.busyLeaseFactor;
 const run=await assigned(row);
 try{
  for(let elapsed=0;elapsed<server.maximumActionSeconds+lease;elapsed+=server.leaseSeconds){run.advance(server.leaseSeconds);run.scheduler.heartbeat(run.worker.id,[run.task.id]);}
  expect(run.scheduler.heartbeat(run.worker.id,[run.task.id]).cancel).toEqual([]);
  expect(run.scheduler.status().running).toBe(1);
  run.advance(lease+1);
  expect(run.scheduler.status().workers.map(worker=>worker.name)).toEqual([]);
  expect(run.scheduler.status().running).toBe(0);
 }finally{run.close();}
});
