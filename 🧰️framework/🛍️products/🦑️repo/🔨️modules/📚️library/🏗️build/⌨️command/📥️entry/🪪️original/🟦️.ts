import{withRepositoryRuntimeEntriesV1}from"../../../📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import{requireCapturedBuildCommandV1,adoptCapturedBuildCommandV1,type CapturedBuildCommandProofV1}from"../../../📥️source/🔏️closure/🚪️command/🟦️.ts";
import{receiveScriptProcessInvocation,readIssuedScriptProcessEnvelopeV1,createIssuedResourceControlV1,withIssuedResourceOperationV1,type ScriptInvocation}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{issueRepositoryScriptProvidersV1}from"../../../../🏃️process/🔌️providers/🟦️.ts";
import{withImplementationPinV1}from"../../../📥️inputs/🔏️revision/🟨️.mjs";
import{dependencyReadmissionCodeV1}from"../../../📥️source/🔏️closure/🔁️dependencies/🟦️.ts";
import{callerRepositoryRootV1}from"../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import{exitIfStaleImplementationV1}from"../../../🧷️format-stamps/🟨️.mjs";
export type{CapturedBuildCommandProofV1}from"../../../📥️source/🔏️closure/🚪️command/🟦️.ts";
/** 🏠️ Projects the issued command workspace independently of its captured implementation source. */
export function capturedCommandWorkspaceV1(invocation:ScriptInvocation):string{return callerRepositoryRootV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities);}
/** 🔏️ Enters an authenticated kernel under its inherited Original, or an explicitly owned auxiliary role, or, when the kernel is given the door role (`door` answers the command line behind it, else nothing), the front door body of that command line: authenticated like every role, but never adopted, because the front door is no command of the captured implementation and what it starts later starts through the pinned group like the command of a front door always did. The pinned graph reader serves no door role: it must omit the graph construction the door body reaches. */
export async function runCapturedCommandKernelV1(args:readonly string[],proof:CapturedBuildCommandProofV1,identity:unknown,loader:unknown,body:(root:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl)=>Promise<void>,auxiliary?:()=>Promise<void>,door?:(args:readonly string[])=>Promise<void>|undefined):Promise<void>{
 try{
  requireCapturedBuildCommandV1(proof,identity,loader);
  proof.recheck();
 }catch(error){
  exitIfStaleImplementationV1(error);
  throw error;
 }
 const served=door?.(args);
 if(served!==undefined)return served;
 adoptCapturedBuildCommandV1(proof);
 if(auxiliary!==undefined)return auxiliary();
 issueRepositoryScriptProvidersV1(process.env);
 try{
  await receiveScriptProcessInvocation(process.env,original=>{
   const run=(invocation:ScriptInvocation)=>{const control=createIssuedResourceControlV1(invocation,"repository:command",0);return withIssuedResourceOperationV1(control,()=>withImplementationPinV1(()=>withRepositoryRuntimeEntriesV1(proof.root,invocation,control,()=>body(capturedCommandWorkspaceV1(invocation),args,invocation,control))));};
   if(process.env.SEMIO_HELD_EXEC_CHANNEL_V1===undefined)return run(original);
   if(process.env.SEMIO_HELD_EXEC_CHANNEL_V1!=="1")throw Error("Exact held exec channel marker required");
   return import("../🤝️runtime-exec/🟦️.ts").then(owner=>owner.withReceivedExecRuntimeV1(original,run));
  });
  proof.recheck();
 }catch(error){
  const code=dependencyReadmissionCodeV1(error);
  if(code!==undefined){process.exitCode=code;return;}
  const {graphMemoryRefusalOfV1}=await import("../../../🧠️memory/🟨️.mjs");
  const refused=graphMemoryRefusalOfV1(error);
  if(refused!==undefined){process.stderr.write(refused.message+"\n");process.exitCode=refused.exitCode;return;}
  exitIfStaleImplementationV1(error);
  const {reportBoundaryErrorV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📣️progress/🟦️.ts");
  reportBoundaryErrorV1(error);
 }
}
