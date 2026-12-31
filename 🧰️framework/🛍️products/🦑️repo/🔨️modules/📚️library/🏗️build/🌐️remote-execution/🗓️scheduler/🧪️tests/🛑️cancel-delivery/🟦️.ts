import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {RemoteExecutionSchedulerV1} from "../../🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import data from "./🔣️.json" with {type:"json"};
import {createHash} from "node:crypto";

const profile=(name:string,startedMs:number):RemoteExecutionWorkerRegistrationV1=>({version:1,name,host:"h",platform:"darwin-arm64",properties:[],concurrency:1,sandbox:"isolated-root",runtime:"test",origin:"m1",startedMs,capacity:{cores:8,memoryMegabytes:16384},confinement:"none",network:"unenforced"});

function world(){
 let now=1_000_000;const blobs=new Map<string,Uint8Array>();
 const content={async has(_:string,hash:string){return blobs.has(hash);},async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!blobs.has(digest.hash));},async read(_:string,digest:RemoteExecutionDigestV1){return blobs.get(digest.hash);},async readActionResult(){return undefined;},async writeActionResult(){}} as unknown as RemoteExecutionContentV1;
 const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:createHash("sha256").update(bytes).digest("hex"),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
 const command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties:[]}})),action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size}}));
 const create=()=>new RemoteExecutionSchedulerV1({content,unmatchedSeconds:30,lingerSeconds:0.05,busyLeaseFactor:1,leaseSeconds:10,cancelGraceSeconds:data.cancelGraceSeconds,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now});
 return {create,action,elapse:(seconds:number)=>{now+=seconds*1000;}};
}

for(const row of data.cases)test(row.name,async()=>{
 const {create,action,elapse}=world(),client=new AbortController();
 let scheduler=create();
 const done=(async()=>{for await(const _ of scheduler.execute({instance:"main",action,skipCacheLookup:false},client.signal));})();
 let worker=scheduler.register(profile("h-100",1000));await Bun.sleep(20);
 const task=(await scheduler.poll(worker.id,1000,new AbortController().signal)).task!;
 const registerAgain=()=>scheduler.register({...profile("h-100",1000),resumed:[{task:task.id,instance:"main",action}]});
 if(row.draining)scheduler.register(profile("h-200",2000));
 if(row.end==="operator")expect(scheduler.abort(task.id.split(".")[0]!)).toHaveLength(1);
 if(row.end==="requester"){client.abort();await Bun.sleep(150);}
 if(row.forgotten==="dropped"){scheduler.deregister(worker.id);worker=registerAgain();}
 else if(row.forgotten==="restarted"){
  const rows=scheduler.journal();scheduler.close();
  scheduler=create();scheduler.restore(rows);worker=registerAgain();
 }else{
  if(row.end==="requester"){elapse(data.cancelGraceSeconds+1);scheduler.sweep();}
  scheduler.sweep();
 }
 const answer=scheduler.heartbeat(worker.id,[task.id]);
 expect(answer.known).toBe(true);
 expect(answer.cancel).toEqual(row.told?[task.id]:[]);
 if(row.told&&row.draining){
  scheduler.heartbeat(worker.id,[]);
  expect(scheduler.status().workers.map(entry=>entry.id)).not.toContain(worker.id);
 }
 scheduler.close();client.abort();await done;
});

test("the independent python model agrees with the cases",()=>{
 expect(Bun.spawnSync(["python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]).exitCode).toBe(0);
});
