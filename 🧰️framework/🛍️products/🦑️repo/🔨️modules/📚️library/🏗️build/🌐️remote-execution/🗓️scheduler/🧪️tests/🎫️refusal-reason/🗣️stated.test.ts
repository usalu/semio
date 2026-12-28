/** 🗣️ Contract: the worker states that a refusal passes by itself when its cause alone does not say so; the scheduler carries that into the typed reason, and the report with its amounts and statement is one the server's closed shape accepts.
 * @see ../../🟦️.ts */
import {createHash} from "node:crypto";
import {expect,test} from "bun:test";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {requireRemoteExecutionShapeV1,type RemoteExecutionDigestV1,type RemoteExecutionTaskResultV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../🟦️.ts";

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;
const cases=[
 {refusal:"not-ready",stated:true,momentary:true},
 {refusal:"not-ready",stated:undefined,momentary:false},
 {refusal:"input-differs",stated:undefined,momentary:true},
 {refusal:"memory",stated:undefined,momentary:true,refusalMegabytes:{measured:100,needed:512}},
] as const;

test("a pinned refusal carries the worker's own statement, and the report is of the closed shape",async()=>{
 for(const [at,row] of cases.entries()){
  const scheduler=new RemoteExecutionSchedulerV1({content,unmatchedSeconds:30,lingerSeconds:0.01,leaseSeconds:1000,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:1000,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0});
  const requester=new AbortController(),rows:RemoteExecutionSnapshotV1[]=[];
  try{
   const id=scheduler.register({version:1,name:"one",origin:"one",properties:[{name:"semio-pin",value:"one"}],concurrency:2,sandbox:"isolated-root",confinement:"none",network:"unenforced"} as never).id;
   const command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["t",String(at)]}));
   const action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:sha(new Uint8Array()),size_bytes:0},do_not_cache:true,platform:{properties:[{name:"semio-offload",value:"if-idle"},{name:"semio-origin",value:"requester"},{name:"semio-pin",value:"one"}]}}));
   const watching=(async()=>{for await(const snapshot of scheduler.execute({instance:"main",action,skipCacheLookup:false},requester.signal))rows.push(snapshot);})();
   const {task}=await scheduler.poll(id,500,new AbortController().signal);
   const report:RemoteExecutionTaskResultV1={version:1,outcome:"refused",status:{code:8,message:"no"},actionResult:null,refusal:row.refusal,...row.stated===undefined?{}:{momentary:row.stated},..."refusalMegabytes" in row?{refusalMegabytes:row.refusalMegabytes}:{}};
   expect(()=>requireRemoteExecutionShapeV1("TaskResult",report,"closed")).not.toThrow();
   scheduler.report(id,task!.id,report);
   await watching;
   expect(rows.at(-1)!.outcome!.refusal,`${row.refusal} ${row.stated}`).toMatchObject({stage:"refused",predicate:row.refusal,momentary:row.momentary,worker:"one"});
  }finally{requester.abort();scheduler.close();}
 }
},60_000);
