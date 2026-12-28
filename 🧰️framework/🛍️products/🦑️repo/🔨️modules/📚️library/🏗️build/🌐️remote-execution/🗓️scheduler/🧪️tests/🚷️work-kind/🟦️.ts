/** 🚷️ Contract: a worker that is not ready for one kind of work keeps every other kind; the cool-downs equal an independent model, and the scheduler places a one-unit action on a worker that just refused a remote operation while it does not offer it that operation again. */
import {createHash} from "node:crypto";
import {expect,setDefaultTimeout,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {readRemoteExecutionPolicyV1,type RemoteExecutionDigestV1,type RemoteExecutionPropertyV1,type RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSchedulerOptionsV1} from "../../🟦️.ts";
import {RefusalCooldownsV1,remoteExecutionWorkKindV1,type RefusalCooldownPolicyV1} from "../../🧊️cooldown/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

setDefaultTimeout(20_000);
const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

const answers=():boolean[]=>{
 let now=0;const cooldowns=new RefusalCooldownsV1({...vectors.policy,scopes:{...readRemoteExecutionPolicyV1().server.refusalScopes,...vectors.scopes} as RefusalCooldownPolicyV1["scopes"]},()=>now),seen:boolean[]=[];
 for(const step of vectors.steps){
  now=step.at*1000;
  if(step.do==="refuse")cooldowns.refuse("w",step.cause as "slots",0,false,step.kind);
  else if(step.do==="succeed")cooldowns.succeed("w",step.kind);
  else if(step.do==="report")cooldowns.revalidate("w",{admitted:true,freeMegabytes:8000});
  else seen.push(cooldowns.blocking("w",0).length===0&&!cooldowns.shunned("w",step.kind!));
 }
 return seen;
};

test("the cool-downs answer every question of the vectors",()=>{expect(answers()).toEqual(vectors.steps.flatMap(step=>step.do==="ask"?[step.open!]:[]));});

test.skipIf(!python)("the independent model answers the vectors alike",async()=>{
 const child=Bun.spawn([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe"});
 expect(JSON.parse(await new Response(child.stdout).text()) as boolean[]).toEqual(answers());
});

test("the policy makes not-ready a kind cause and the kind is read from the action",()=>{
 expect(readRemoteExecutionPolicyV1().server.refusalScopes["not-ready"]).toBe("kind");
 expect(remoteExecutionWorkKindV1([{name:"semio-operation",value:"graph"},{name:"semio-checkout-test",value:"1"}])).toBe("operation:graph");
 expect(remoteExecutionWorkKindV1([{name:"semio-checkout-test",value:"1"}])).toBe("test");
 expect(remoteExecutionWorkKindV1([{name:"semio-offload-format",value:"argv-1"}])).toBe("unit");
});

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
 action(properties:readonly RemoteExecutionPropertyV1[],salt:string):RemoteExecutionDigestV1{
  const platform={properties:[...properties]},command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(salt)}));
 }
}
const offered=[{name:"semio-operation",value:"graph"}];
const profile=(name:string):RemoteExecutionWorkerRegistrationV1=>({version:1,name,host:"h",platform:"darwin-arm64",properties:offered,concurrency:4,sandbox:"isolated-root",runtime:"test",confinement:"full",network:"denied",origin:name,startedMs:1} as unknown as RemoteExecutionWorkerRegistrationV1);

test("a worker that is not ready for a remote operation takes a one-unit action at once and that operation only after the cool-down",async()=>{
 let now=1_000_000;const memory=new Memory(),abort=new AbortController();
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:600,lingerSeconds:600,leaseSeconds:600,maximumAttempts:3,defaultActionSeconds:600,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:10,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now} as RemoteExecutionSchedulerOptionsV1);
 const submit=(action:RemoteExecutionDigestV1)=>void(async()=>{for await(const _ of scheduler.execute({instance:"main",action,skipCacheLookup:false},abort.signal)){}})();
 const polled=(id:string,milliseconds:number)=>scheduler.poll(id,milliseconds,abort.signal);
 const operation=memory.action([...offered,{name:"semio-offload",value:"queue"},{name:"semio-origin",value:"requester"}],"operation"),unit=memory.action([],"unit");
 const worker=scheduler.register(profile("unready"));
 submit(operation);
 const first=(await polled(worker.id,500)).task!;
 expect(first.action).toEqual(operation);
 scheduler.report(worker.id,first.id,{version:1,outcome:"refused",refusal:"not-ready",status:{code:8,message:"not Ready"},actionResult:null} as never);
 expect(scheduler.status().workers[0]).toMatchObject({headroom:true});
 submit(unit);
 expect((await polled(worker.id,500)).task?.action,"the unit is placed at once").toEqual(unit);
 expect((await polled(worker.id,30)).task,"the operation is not offered again").toBeNull();
 const waiting=polled(worker.id,2000);now+=11_000;scheduler.sweep(true);
 expect((await waiting).task?.action).toEqual(operation);
 abort.abort();scheduler.close();
});
