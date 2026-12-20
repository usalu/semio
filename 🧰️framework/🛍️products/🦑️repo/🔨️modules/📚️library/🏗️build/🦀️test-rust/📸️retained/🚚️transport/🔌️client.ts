import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import executionPolicy from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/🔣️policy.json" with {type:"json"};
import {createFleetRegistryV1,fleetHeadersV1,fleetIdentityDirectoryV1,readFleetMachineV1,signFleetDocumentV1,type FleetRegistryV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {openOffloadSessionV1} from "../../../🌐️remote-execution/🚀️offload/🟦️.ts";
import {shipOffloadActionV1} from "../../../🌐️remote-execution/🚀️offload/📜️action/🟦️.ts";
import {executeOffloadV1,runBoundedOffloadPhaseV1,type OffloadExecutionV1,type OffloadStageV1} from "../../../🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts";
import {readSignedRetainedRustWorkerRequestV1,RETAINED_RUST_WORKER_REQUEST_LABEL_V1,RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1,retainedRustWorkerRequestTextV1,type RetainedRustWorkerRequestV1} from "../👷️worker/📥️request.ts";
import {verifyRetainedRustWorkerCompletionV1,type RetainedRustWorkerReceiptV1} from "../👷️worker/📤️complete.ts";
import {retainedRustActionSpecV1,RETAINED_RUST_TRANSPORT_POLICY_V1} from "./🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
type Ports=Readonly<{open?:typeof openOffloadSessionV1;ship?:typeof shipOffloadActionV1;execute?:typeof executeOffloadV1;document?:typeof signFleetDocumentV1;headers?:typeof fleetHeadersV1;registry?:(root:string)=>FleetRegistryV1}>;
type Outcome=Extract<OffloadExecutionV1,{kind:"declined"}>|Readonly<{kind:"verified";receipt:RetainedRustWorkerReceiptV1}>;
const cancelled=()=>({kind:"declined",reason:"cancelled",detail:""} as const);
const invalid=(detail:string)=>({kind:"declined",reason:"worker-policy",detail} as const);

function localRegistry(root:string):FleetRegistryV1{
 const machine=readFleetMachineV1(root);
 if(!machine?.storeRoot)throw Error("Registered retained Rust submitter required");
 return createFleetRegistryV1({storeRoot:machine.storeRoot,group:machine.group,pinsPath:join(fleetIdentityDirectoryV1(root),"pins-execution.json")});
}

/** 📤️ Sends one exact signed retained Rust submission and independently verifies its terminal. */
export async function submitRetainedRustTestV1(input:Readonly<{workspace:string;memoRoot:string;environment:Environment;request:RetainedRustWorkerRequestV1;signal:AbortSignal;onStage?:(stage:OffloadStageV1)=>void;ports?:Ports}>):Promise<Outcome>{
 const {workspace,request,environment,signal,ports={}}=input,root=resolve(workspace);
 if(signal.aborted)return cancelled();
 const session=await (ports.open??openOffloadSessionV1)({workspace:root,root:input.memoRoot,environment,queue:true,signal});
 if("decline"in session)return {kind:"declined",reason:session.decline,detail:session.detail};
 if(session.executionAuth!=="fleet-submit"||session.executionToken!==undefined||session.workspace===undefined||resolve(session.workspace)!==root)return invalid("Authenticated retained Rust execution session required");
 const registry=(ports.registry??localRegistry)(root);
 const signed=(ports.document??signFleetDocumentV1)(root,"submit",RETAINED_RUST_WORKER_REQUEST_LABEL_V1,retainedRustWorkerRequestTextV1(request));
 if(!signed||signed.origin!==request.submitter)return invalid("Exact retained Rust submitter signature required");
 const submission={request,signature:signed.signature},text=JSON.stringify(submission);
 if(Buffer.byteLength(text)>RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1)return invalid("Bounded retained Rust submission required");
 const verified=await readSignedRetainedRustWorkerRequestV1(submission,{worker:request.worker,platform:request.platform,now:Date.now(),maximumMilliseconds:executionPolicy.child.maximumElapsedMilliseconds},registry);
 if(signal.aborted)return cancelled();
 const staging=mkdtempSync(join(tmpdir(),"semio-retained-rust-"));
 try{
  const path=join(staging,RETAINED_RUST_TRANSPORT_POLICY_V1.requestFile);
  writeFileSync(path,text,{flag:"wx",mode:0o600});
  const action=retainedRustActionSpecV1(verified,path);
  const phase=await runBoundedOffloadPhaseV1(upload=>(ports.ship??shipOffloadActionV1)({...action,content:session.content,instance:session.instance,signal:upload}),{
   cancelled:signal,milliseconds:Math.min(OFFLOAD_POLICY_V1.timeouts.requestMilliseconds,Math.max(1,verified.expiresAtMs-Date.now())),
   discard:value=>{if(!("declined"in value))void value.release().catch(()=>{});},
  });
  if(phase.kind==="cancelled")return cancelled();
  if(phase.kind==="timeout")return {kind:"declined",reason:"infrastructure",detail:"Retained Rust submission upload timed out"};
  const built=phase.value;
  if("declined"in built)return {kind:"declined",reason:built.declined,detail:built.detail};
  try{
   if(signal.aborted)return cancelled();
   const remaining=verified.expiresAtMs-Date.now();
   if(remaining<=0)return invalid("Current retained Rust submission required");
   const result=await (ports.execute??executeOffloadV1)({endpoint:session.endpoint,token:undefined,instance:session.instance,action:built.digest,submission:"once",
    sign:(method,body)=>(ports.headers??fleetHeadersV1)(root,"submit","execution","POST",`http://x/${method}`,body),signal,onStage:input.onStage,
    executeMilliseconds:remaining,deadlineMilliseconds:verified.budgetSeconds*1000});
   if(result.kind==="declined")return result;
   if(signal.aborted)return cancelled();
   const wire=result.actionResult,bytes=wire.stdout_raw;
   if(result.cached||wire.stdout_digest!==undefined||!(bytes instanceof Uint8Array)||bytes.byteLength===0||bytes.byteLength>RETAINED_RUST_TRANSPORT_POLICY_V1.maximumReceiptBytes)return invalid("One bounded uncached retained Rust terminal required");
   let receipt:RetainedRustWorkerReceiptV1;
   try{
    receipt=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)) as RetainedRustWorkerReceiptV1;
    await verifyRetainedRustWorkerCompletionV1(verified,receipt,registry);
   }catch{return signal.aborted?cancelled():invalid("Authenticated retained Rust terminal required");}
   if(signal.aborted)return cancelled();
   if((wire.exit_code??0)!==receipt.harness.exitCode)return invalid("Retained Rust transport exit differs from the signed harness");
   return {kind:"verified",receipt};
  }finally{await built.release().catch(()=>{});}
 }finally{rmSync(staging,{recursive:true,force:true});}
}
