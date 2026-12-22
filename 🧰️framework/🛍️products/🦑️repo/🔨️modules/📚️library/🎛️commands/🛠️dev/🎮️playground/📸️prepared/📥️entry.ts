import {resolve} from "node:path";
import {createIssuedResourceControlV1,receiveScriptProcessInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireCapturedBuildCommandV1,type CapturedBuildCommandProofV1} from "../../../../🏗️build/📥️source/🔏️closure/🚪️command/🟦️.ts";
import {withRepositoryCompilerRuntimeEntriesV1} from "../../../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../../🏃️process/🔌️providers/🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../../🌱️birth/📨️playground-request/🟦️.ts";
import {withPreparedPlaygroundCutChildV1} from "./🟦️.ts";

/** 📥️ Runs the exact source-cut request inside its compiler-authenticated owner. */
export async function runCapturedBuildSourceV1(argv:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 requireCapturedBuildCommandV1(proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity);
 await receiveScriptProcessInvocation(process.env,async invocation=>{
  const workspace=resolve(proof.root),request=rootDevPlaygroundRequestV1(argv),original=readOwnedBuildInvocationV1(workspace,invocation,argv);
  if(!request?.sourceCut||request.profile!==original.buildMode||resolve(original.workspaceRoot)!==workspace)throw Error("Exact captured playground Original required");
  issueRepositoryScriptProvidersV1(process.env);
  const control=createIssuedResourceControlV1(invocation,"dev:playground:captured",0);
  await withRepositoryCompilerRuntimeEntriesV1(original.codeRoot,invocation,control,async()=>{
   const {dispatchRetainedBrowserColdV1,runRetainedBrowserColdV1}=await import("../🤝️successor/🟦️.ts");
   if(await dispatchRetainedBrowserColdV1(workspace,invocation,argv,request,runRetainedBrowserColdV1,line=>console.log(line)))return;
   await withPreparedPlaygroundCutChildV1(workspace,invocation,argv,control,{stdout:process.stdout,stderr:process.stderr});
  });
 });
}
