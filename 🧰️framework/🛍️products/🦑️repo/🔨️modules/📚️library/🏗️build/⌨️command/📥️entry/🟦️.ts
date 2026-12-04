import{withRepositoryRuntimeEntriesV1}from"../../📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import{requireCapturedBuildCommandV1,adoptCapturedBuildCommandV1,type CapturedBuildCommandProofV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";
import{receiveScriptProcessInvocation,createIssuedResourceControlV1,withIssuedResourceOperationV1,type ScriptInvocation}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{issueRepositoryScriptProvidersV1}from"../../../🏃️process/🔌️providers/🟦️.ts";
import{withImplementationPinV1}from"../../📥️inputs/🔏️revision/🟨️.mjs";
import{dependencyReadmissionCodeV1}from"../../📥️source/🔏️closure/🔁️dependencies/🟦️.ts";
import{exitIfStaleImplementationV1}from"../../🧷️format-stamps/🟨️.mjs";
import{GRAPH_FARM_WORKER_ROLE_V1,runCapturedGraphFarmWorkerV1}from"../../🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🪆️captured/🟨️.mjs";
export type{CapturedBuildCommandProofV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";
/** 🔏️ Enters one authenticated verb kernel under the inherited Original without another capacity grant; when the whole command line is the graph farm worker role it serves as a farm worker of the snapshot it runs from instead, which answers its parent over its channel and receives no invocation. */
export async function runCapturedRepositoryKernelV1(args:readonly string[],proof:CapturedBuildCommandProofV1,identity:unknown,loader:unknown,body:(root:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl)=>Promise<void>):Promise<void>{
 try{
  requireCapturedBuildCommandV1(proof,identity,loader);
  proof.recheck();
 }catch(error){
  exitIfStaleImplementationV1(error);
  throw error;
 }
 adoptCapturedBuildCommandV1(proof);
 if(args.length===1&&args[0]===GRAPH_FARM_WORKER_ROLE_V1)return runCapturedGraphFarmWorkerV1();
 issueRepositoryScriptProvidersV1(process.env);
 try{
  await receiveScriptProcessInvocation(process.env,original=>{
   const control=createIssuedResourceControlV1(original,"repository:command",0);
   return withIssuedResourceOperationV1(control,()=>withImplementationPinV1(()=>withRepositoryRuntimeEntriesV1(proof.root,original,control,()=>body(proof.root,args,original,control))));
  });
  proof.recheck();
 }catch(error){
  const code=dependencyReadmissionCodeV1(error);
  if(code!==undefined){process.exitCode=code;return;}
  const {graphMemoryRefusalOfV1}=await import("../../🧠️memory/🟨️.mjs");
  const refused=graphMemoryRefusalOfV1(error);
  if(refused!==undefined){process.stderr.write(refused.message+"\n");process.exitCode=refused.exitCode;return;}
  exitIfStaleImplementationV1(error);
  const {reportBoundaryErrorV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📣️progress/🟦️.ts");
  reportBoundaryErrorV1(error);
 }
}
