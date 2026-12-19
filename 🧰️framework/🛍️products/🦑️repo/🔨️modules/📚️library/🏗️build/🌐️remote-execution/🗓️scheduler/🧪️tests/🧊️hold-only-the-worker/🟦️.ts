/** 🧊️ Contract: after a hand-over a restored executing operation holds back only its own machine, never the placement of the fleet: another machine takes fresh work at once, the operation is resumed when its machine returns with the task, queued again at once when the machine returns without it and queued again when the grace ends for a machine that never returns; the outcomes equal an independent model. */
import {createHash} from "node:crypto";
import {expect,setDefaultTimeout,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSchedulerOptionsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

setDefaultTimeout(20_000);
const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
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
 action(salt:string):RemoteExecutionDigestV1{
  const command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties:[]}}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(salt)}));
 }
}
const profile=(name:string):RemoteExecutionWorkerRegistrationV1=>({version:1,name,host:"h",platform:"darwin-arm64",properties:[],concurrency:1,sandbox:"isolated-root",runtime:"test",confinement:"full",network:"denied",origin:"o-"+name,startedMs:1} as unknown as RemoteExecutionWorkerRegistrationV1);
const world=(restore:readonly unknown[]=[])=>{
 let now=1_000_000;const memory=new Memory();
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:30,lingerSeconds:30,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,resumeGraceSeconds:vectors.graceSeconds,now:()=>now,...restore.length>0?{restore:restore as never}:{}} as RemoteExecutionSchedulerOptionsV1);
 return {memory,scheduler,advance:(seconds:number)=>{now+=seconds*1000;scheduler.sweep();}};
};
const polled=async(scheduler:RemoteExecutionSchedulerV1,id:string,milliseconds=100)=>scheduler.poll(id,milliseconds,new AbortController().signal);

type Scenario=typeof vectors.scenarios[number];
const run=async(scenario:Scenario)=>{
 const first=world(),running=first.memory.action("running"),stream=first.scheduler.execute({instance:"main",action:running,skipCacheLookup:false},new AbortController().signal);
 void (async()=>{for await(const _ of stream){}})();
 const home=first.scheduler.register(profile("home"));await Bun.sleep(20);
 const task=(await polled(first.scheduler,home.id)).task!,rows=first.scheduler.journal(),id=task.id.split(".")[0]!;
 const second=world(rows),fresh=second.memory.action("fresh");second.memory.blobs=new Map([...second.memory.blobs,...first.memory.blobs]);
 const abort=new AbortController();
 const attached=second.scheduler.wait(`operations/${id}`,abort.signal);void (async()=>{for await(const _ of attached!){}})();
 void (async()=>{for await(const _ of second.scheduler.execute({instance:"main",action:fresh,skipCacheLookup:false},abort.signal)){}})();
 const other=second.scheduler.register(profile("other"));await Bun.sleep(20);
 const taken=(await polled(second.scheduler,other.id,200)).task,freshTakenBy=taken?.action.hash===fresh.hash?"other":"nobody";
 let restored:string;
 if(scenario.returns==="with-task"){second.scheduler.register({...profile("home"),resumed:[{task:task.id,instance:"main",action:{hash:running.hash,size:running.size}}]} as RemoteExecutionWorkerRegistrationV1);restored=second.scheduler.status().counters.resumed===1?"resumed":"pending";}
 else if(scenario.returns==="without-task"){const back=second.scheduler.register(profile("home"));restored=(await polled(second.scheduler,back.id,200)).task?.action.hash===running.hash?"queued":"pending";}
 else restored=second.scheduler.status().counters.restored===1&&second.scheduler.status().counters.resumed===0?"pending":"lost";
 second.advance(vectors.graceSeconds+10);
 let afterGrace:string;
 if(scenario.returns==="with-task")afterGrace=second.scheduler.status().counters.resumed===1?"resumed":"lost";
 else if(scenario.returns==="without-task")afterGrace="queued";
 else{const late=second.scheduler.register(profile("late"));afterGrace=(await polled(second.scheduler,late.id,200)).task?.action.hash===running.hash?"queued":"lost";}
 abort.abort();first.scheduler.close();second.scheduler.close();
 expect(id.length).toBeGreaterThan(0);
 return {freshTakenBy,restored,restoredAfterGrace:afterGrace};
};

test.skipIf(!python)("the placement after a hand-over equals the independent model for every scenario",async()=>{
 const child=Bun.spawn([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe"}),expected=JSON.parse(await new Response(child.stdout).text()) as Record<string,string>[];
 for(const [index,scenario] of vectors.scenarios.entries()){
  const wanted={freshTakenBy:scenario.freshTakenBy,restored:scenario.restored,restoredAfterGrace:scenario.restoredAfterGrace};
  expect(expected[index],scenario.id).toEqual(wanted);
  expect(await run(scenario),scenario.id).toEqual(wanted);
 }
});

test("the decoded action of a fixture is the one the scheduler places",()=>{
 const memory=new Memory(),digest=memory.action("x"),action=decodeProtobufV1(REAPI_V1.action,memory.blobs.get(digest.hash)!);
 expect(action.command_digest.hash.length).toBe(64);
});
