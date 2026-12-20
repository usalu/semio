import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import {GRPC_CODES_V1,GrpcErrorV1,startGrpcServerV1,type GrpcHandlersV1} from "../../../📡️wire/🚪️grpc/🟦️.ts";
import {remoteExecutionOperationV1} from "../../../🖥️server/🟦️.ts";
import {executeOffloadV1} from "../../🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../📐️policy/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};
import strictSubmissions from "./single-submission.json" with {type:"json"};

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


test("one authenticated submission reattaches only to its accepted operation",async()=>{
 const {Database}=await import("bun:sqlite"),sql=new Database(":memory:");
 try{
  for(const vector of strictSubmissions){
   let submits=0;
   const attaches:string[]=[];
   const {server,endpoint}=await served({
    [`${NS}.Execution/Execute`]:async function*(request){
     submits++;
     expect(request.skip_cache_lookup).toBe(true);
     if(vector.ack)yield operation("EXECUTING");
     if(submits>1)throw new GrpcErrorV1(GRPC_CODES_V1.INVALID_ARGUMENT,"unexpected repeat");
     throw new GrpcErrorV1(GRPC_CODES_V1.UNAVAILABLE,"ambiguous transport");
    },
    [`${NS}.Execution/WaitExecution`]:async function*(request){
     attaches.push(request.name);
     if(!vector.waitFound)throw new GrpcErrorV1(GRPC_CODES_V1.NOT_FOUND,"unknown operation");
     yield operation("COMPLETED",{status:{code:0,message:""},actionResult:encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0}),cached:false,worker:"w9"});
    },
   });
   try{
    const outcome=await executeOffloadV1({endpoint,token:vector.bearer?"fixture-token":undefined,...vector.bearer?{}:{sign:()=>({})},
     instance:"main",action:{hash:DIGEST.hash,size_bytes:1},submission:"once",pause:async()=>undefined});
    const expected=sql.query("select ?1 and ?2 and not ?3 as completed, not ?3 as submits, ?1 and not ?3 as attaches")
     .get(Number(vector.ack),Number(vector.waitFound),Number(vector.bearer));
    expect<unknown>({completed:Number(outcome.kind==="done"),submits,attaches:attaches.length},vector.id).toEqual(expected);
    expect(attaches.every(name=>name==="operations/test"),vector.id).toBe(true);
   }finally{await server.stop();}
  }
 }finally{sql.close();}
});
