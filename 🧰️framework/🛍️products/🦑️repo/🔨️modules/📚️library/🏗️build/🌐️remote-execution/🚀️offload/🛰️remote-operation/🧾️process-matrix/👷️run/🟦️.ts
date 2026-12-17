import {beginProcessMatrixWorkerCommandSourceV1} from "../📸️source/🟦️.ts";
import {processMatrixWorkerSignatureTextV1,readProcessMatrixWorkerSealedV1,processMatrixWorkspaceArgumentsV1} from "../🟦️.ts";
import {remoteFaultV1,type RemoteOperationRequestV1,type RemoteOperationResultV1} from "../../📐️policy/🟦️.ts";
import type {CheckoutTestBeginV1} from "../../../🔬️checkout-test/👷️worker/🟦️.ts";

/** 👷️ Runs only the derived retained matrix command and signs evidence against the verified source. */
export async function beginProcessMatrixWorkerRunV1(input:Readonly<{workspace:string;repo:string;environment:Readonly<Record<string,string|undefined>>;request:RemoteOperationRequestV1;worker:string;signal:AbortSignal;sign:(text:string)=>Readonly<{origin:string;signature:string}>|undefined;now:()=>number}>):Promise<CheckoutTestBeginV1>{
 const held=await beginProcessMatrixWorkerCommandSourceV1(input.workspace,input.request,input.worker,input.signal),started=input.now();
 const drop=new Set(["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SCRIPT_CAPABILITIES","SEMIO_BUILD_GRAPH_PATH","SEMIO_BUILD_GRAPH_DIGEST","SEMIO_BUILD_REUSE_GRAPH"]),environment={...Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined&&!drop.has(row[0]))),SEMIO_TEST_FILE_OFFLOAD:"never",SEMIO_BUILD_MODE:"release",SEMIO_LANGUAGE:input.request.language};
 return Object.freeze({kind:"run" as const,argv:Object.freeze([input.repo,...processMatrixWorkspaceArgumentsV1(held.argv)]),cwd:input.workspace,env:environment,nonce:input.request.nonce,origin:input.worker,
  dispose:held.dispose,onEnd:async()=>{await held.closed;},
  async finish(streams:Readonly<{exitCode:number;stdout:Uint8Array;stderr:Uint8Array}>){
   let result:RemoteOperationResultV1;
   try{const stdout=new TextDecoder("utf-8",{fatal:true}).decode(streams.stdout),evidence=await held.finish(streams.exitCode,stdout),text=processMatrixWorkerSignatureTextV1(held.invocation,evidence),signed=input.sign(text);if(!signed||signed.origin!==input.worker)throw Error("Actual worker signature required");const sealed=readProcessMatrixWorkerSealedV1({version:1,invocation:held.invocation,evidence,signature:signed.signature},held.invocation);result={version:1,kind:"operation",origin:input.worker,operation:held.invocation.operation,status:"done",exitCode:0,seconds:Math.round((input.now()-started)/100)/10,tail:{stdout:"",stderr:""},result:sealed};}
   catch{held.dispose();await held.closed;result={version:1,kind:"operation",origin:input.worker,operation:held.invocation.operation,status:"failed",exitCode:streams.exitCode,seconds:Math.round((input.now()-started)/100)/10,tail:{stdout:"",stderr:""},fault:remoteFaultV1("failed",{operation:held.invocation.operation,code:1,tail:"retained Process matrix evidence unavailable"})};}
   return{exitCode:result.status==="done"?0:1,stdout:new TextEncoder().encode(JSON.stringify(result)),stderr:streams.stderr};
  }});
}
