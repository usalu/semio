/** ⏳️ Replays a single queued interval across loss of its subscribed scheduler stream. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./fleet-requeue-deadline.json" with {type:"json"};
const root=process.cwd();
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/";
const from=(path:string)=>import(pathToFileURL(join(root,base,path)).href);
const {executeOffloadV1}=await from("🚀️offload/🔌️client/🟦️.ts");
const {startGrpcServerV1,GrpcErrorV1,GRPC_CODES_V1}=await from("📡️wire/🚪️grpc/🟦️.ts");
const {remoteExecutionOperationV1}=await from("🖥️server/🟦️.ts");
const {encodeProtobufV1,REAPI_V1}=await from("📡️wire/📦️protobuf/🟦️.ts");
const service="build.bazel.remote.execution.v2.Execution";
const action={hash:"a".repeat(64),size:1};
const operation=(stage:string)=>remoteExecutionOperationV1({name:"operations/requeue-fixture",instance:"main",action,stage,
 ...(stage==="COMPLETED"?{outcome:{status:{code:0,message:""},actionResult:encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0}),cached:false,worker:"fixture"}}:{})});
for(const row of vectors.cases){
 let resumes=0,submissions=0;
 const server=await startGrpcServerV1({host:"127.0.0.1",port:0,handlers:{
  [service+"/Execute"]:async function*(){
   submissions++;
   yield operation("EXECUTING");
   yield operation("QUEUED");
   await Bun.sleep(row.disconnectAfter);
   throw new GrpcErrorV1(GRPC_CODES_V1.UNAVAILABLE,"fixture stream interruption");
  },
  [service+"/WaitExecution"]:async function*(){
   resumes++;
   yield operation("QUEUED");
   await Bun.sleep(row.completeAfterAttach);
   yield operation("COMPLETED");
  },
 }});
 try{
  const start=performance.now();
  const result=await executeOffloadV1({endpoint:server.url,token:undefined,instance:"main",action:{hash:action.hash,size_bytes:action.size},
   requeueMilliseconds:vectors.queueBudget,deadlineMilliseconds:10000,executeMilliseconds:12000,pause:async()=>{}});
  assert.equal(submissions,1);
  assert.equal(resumes,1);
  console.log(JSON.stringify({name:row.name,expected:row.expected,actual:result.kind,reason:result.reason??null,
   elapsedMs:Math.round(performance.now()-start),submissions,resumes}));
  if(process.argv.includes("--verify"))assert.equal(result.kind,row.expected);
 }finally{await server.stop();}
}
