/** 📣️ Contract: the answer of a worker's heartbeat carries what the scheduler holds that wants this worker: a report of a requester that found no room counts as declined (pinned when it names the machine) for the window and then ends, a queued operation pinned to the worker counts as pinned, and a worker nothing wants gets no demand at all.
 * @see ../🟦️.ts */
import {createHash} from "node:crypto";
import {expect,test} from "bun:test";
import executionSchema from "../../../../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import {requireRemoteExecutionShapeV1} from "../../../🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSchedulerOptionsV1} from "../../🟦️.ts";

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:sha(bytes),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(){}
 async readActionResult(){return undefined;}
 async writeActionResult(){}
}
const profile=(name:string):RemoteExecutionWorkerRegistrationV1=>({version:1,name,host:"h",platform:"darwin-arm64",properties:[],concurrency:2,sandbox:"isolated-root",runtime:"test",confinement:"full",network:"denied",origin:"o-"+name,startedMs:1} as unknown as RemoteExecutionWorkerRegistrationV1);
const world=()=>{
 let now=1_000_000;
 const scheduler=new RemoteExecutionSchedulerV1({content:new Memory(),unmatchedSeconds:600,lingerSeconds:30,leaseSeconds:30,maximumAttempts:5,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,resumeGraceSeconds:60,now:()=>now} as RemoteExecutionSchedulerOptionsV1);
 return {scheduler,advance:(seconds:number)=>{now+=seconds*1000;}};
};

test("a declined operation is demand for every other worker and for its pin, for the window of the policy, once per requester and operation",()=>{
 const w=world(),window=readRemoteExecutionPolicyV1().server.demandWindowSeconds,home=w.scheduler.register(profile("home")),other=w.scheduler.register(profile("other"));
 expect(w.scheduler.heartbeat(home.id,[]).demand,"nothing wants an idle worker").toBeUndefined();
 w.scheduler.reportDemand({version:1,requester:"o-asker",operation:"cargo:1",megabytes:1024});
 w.scheduler.reportDemand({version:1,requester:"o-asker",operation:"cargo:1",megabytes:1024});
 w.scheduler.reportDemand({version:1,requester:"o-asker",operation:"cargo:2",megabytes:1024,pin:"o-home"});
 const answer=w.scheduler.heartbeat(home.id,[]);
 expect(answer.demand).toEqual({version:1,queued:0,pinned:1,declined:1,windowSeconds:window});
 requireRemoteExecutionShapeV1("HeartbeatAnswer",answer,"Closed heartbeat answer required");
 expect(w.scheduler.heartbeat(other.id,[]).demand,"the pin of the other operation is not its demand").toEqual({version:1,queued:0,pinned:0,declined:1,windowSeconds:window});
 w.scheduler.reportDemand({version:1,requester:"o-home",operation:"cargo:3",megabytes:1024});
 expect(w.scheduler.heartbeat(home.id,[]).demand?.declined,"the demand of its own machine is never its demand").toBe(1);
 w.advance(window+1);
 expect(w.scheduler.heartbeat(home.id,[]).demand,"the window ends").toBeUndefined();
 expect(w.scheduler.heartbeat("unknown",[]).known).toBe(false);
});


test("the bounded heartbeat response covers every admitted cancellation and its demand envelope",async()=>{
 const {maximumReplyBytes}=executionSchema.definitions.HeartbeatWire.const;
 const input=executionSchema.definitions.Heartbeat.properties.running;
 const cancellation=executionSchema.definitions.HeartbeatAnswer.properties.cancel;
 expect(cancellation.maxItems).toBe(input.maxItems);
 expect(maximumReplyBytes).toBeGreaterThanOrEqual(input.maxItems*(input.items.maxLength*6+3)+1024);
 for(const character of ["\u0000","\ud800","\udc00","🧩",'"',"\\"]){
  expect(new TextEncoder().encode(JSON.stringify(character)).length-2).toBeLessThanOrEqual(6);
 }
 const digits=[0,1,2,3,4,5,6,7,14,15,16,17,18,19,20,21];
 const ids=Array.from({length:input.maxItems},(_,index)=>"\u0000".repeat(61)+String.fromCharCode(digits[(index>>8)&15]!,digits[(index>>4)&15]!,digits[index&15]!));
 requireRemoteExecutionShapeV1("Heartbeat",{version:1,running:ids},"Closed heartbeat required");
 const w=world(),worker=w.scheduler.register(profile("bound"));
 const state=(w.scheduler as unknown as {workers:Map<string,{cancel:Set<string>}>}).workers.get(worker.id)!;
 for(const id of ids)state.cancel.add(id);
 const answer=w.scheduler.heartbeat(worker.id,ids);
 expect(answer.cancel).toEqual(ids);
 requireRemoteExecutionShapeV1("HeartbeatAnswer",answer,"Closed heartbeat answer required");
 const limits=executionSchema.definitions.Demand.properties;
 const response={...answer,demand:{version:1,queued:limits.queued.maximum,pinned:limits.pinned.maximum,declined:limits.declined.maximum,windowSeconds:limits.windowSeconds.maximum}};
 requireRemoteExecutionShapeV1("HeartbeatAnswer",response,"Closed heartbeat answer required");
 expect((await Response.json(response).arrayBuffer()).byteLength).toBeLessThanOrEqual(maximumReplyBytes);
 expect(()=>requireRemoteExecutionShapeV1("HeartbeatAnswer",{...answer,cancel:[...ids,ids[0]]},"Closed heartbeat answer required")).toThrow();
});
