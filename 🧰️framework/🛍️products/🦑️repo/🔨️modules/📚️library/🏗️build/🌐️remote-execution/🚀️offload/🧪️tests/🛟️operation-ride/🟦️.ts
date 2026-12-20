import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import {startGrpcServerV1,type GrpcHandlersV1} from "../../../📡️wire/🚪️grpc/🟦️.ts";
import {remoteExecutionOperationV1} from "../../../🖥️server/🟦️.ts";
import {executeOffloadV1} from "../../🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../📐️policy/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

/** 🛟️ Contract: the requester of a remote operation (a build that runs for minutes on one worker) rides through a silent re-attach after a scheduler hand-over instead of giving the operation up; a one-unit offload still ends at once. The outcome of every case equals an independent Python model.
 * @see ../../🔌️client/🟦️.ts */
const NS="build.bazel.remote.execution.v2",DIGEST={hash:"0".repeat(64),size:1};
const operation=(stage:"QUEUED"|"EXECUTING"|"COMPLETED",outcome?:object)=>remoteExecutionOperationV1({name:"operations/test",instance:"main",action:DIGEST,stage,...outcome===undefined?{}:{outcome:outcome as never}});
const hang=():Promise<never>=>new Promise(()=>{});
const served=async(handlers:GrpcHandlersV1)=>{const server=await startGrpcServerV1({host:"127.0.0.1",port:0,handlers});return {server,endpoint:server.url};};

test("the ride-through of a remote operation is longer than the one of a unit, and the same outcomes come out of an independent model",async()=>{
 expect(OFFLOAD_POLICY_V1.timeouts.operationRideThroughMilliseconds).toBeGreaterThan(OFFLOAD_POLICY_V1.timeouts.rideThroughMilliseconds);
 expect(OFFLOAD_POLICY_V1.timeouts.operationRequeueMilliseconds).toBeGreaterThan(OFFLOAD_POLICY_V1.deadline.requeueMilliseconds);
 const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8",input:JSON.stringify(vectors)});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as string[];
 for(const [index,row] of vectors.cases.entries()){
  let attaches=0;
  const {server,endpoint}=await served({
   [`${NS}.Execution/Execute`]:async function*(){yield operation("EXECUTING");await hang();},
   [`${NS}.Execution/WaitExecution`]:async function*(){attaches++;if(attaches<=row.silentAttaches)await hang();yield operation("COMPLETED",{status:{code:0,message:""},actionResult:encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0}),cached:false,worker:"w9"});},
  });
  try{
   const outcome=await executeOffloadV1({endpoint,token:undefined,instance:"main",action:{hash:DIGEST.hash,size_bytes:1},silenceMilliseconds:vectors.silenceMilliseconds,reattachMilliseconds:vectors.attachMilliseconds,rideThroughMilliseconds:vectors.rideMilliseconds,executeMilliseconds:30000,pause:async()=>undefined,...row.retrySilentAttach?{retrySilentAttach:true}:{}});
   const text=outcome.kind==="done"?"done":`declined:${outcome.detail.replace(/ for .*$/u,"").replace(/ [0-9]+ s: .*$/u,"").replace(/^(silent after attach).*$/u,"$1").replace(/^the server stayed away.*$/u,"the server stayed away")}`;
   expect(text,row.name).toBe(expected[index]!);
  }finally{await server.stop();}
 }
},30000);
