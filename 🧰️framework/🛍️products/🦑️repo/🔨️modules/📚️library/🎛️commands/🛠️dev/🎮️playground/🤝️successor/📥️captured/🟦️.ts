import {join,resolve} from "node:path";
import {realpath} from "node:fs/promises";
import {receiveScriptProcessInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireCapturedBuildCommandV1,adoptCapturedBuildCommandV1,type CapturedBuildCommandProofV1} from "../../../../../🏗️build/📥️source/🔏️closure/🚪️command/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../../../🏗️build/📥️caller/🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../../../🌱️birth/📨️playground-request/🟦️.ts";
import {withRootReceivedPlaygroundV1,rootReceivedPlaygroundV1,admitRootReceivedPlaygroundDependenciesV1} from "../../../📸️cut/🚪️entry/🟦️.ts";
import {receivedPlaygroundSuccessorV1} from "../../../📸️cut/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../../../🏃️process/🔌️providers/🟦️.ts";
import {ServeScript} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts";

/** 🚸️ Runs only the authenticated successor child inside its exact retained overlay. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 requireCapturedBuildCommandV1(proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity);proof.recheck();adoptCapturedBuildCommandV1(proof);
 const request=rootDevPlaygroundRequestV1(args);if(!request?.sourceCutDigest||request.renderer!=="react"||request.profile!=="prototype")throw Error("Exact retained browser successor request required");
 const root=await realpath(process.cwd()),prior=process.argv;process.argv=[process.execPath,join(root,"📜️script.ts"),...args];
 try{await receiveScriptProcessInvocation(process.env,async invocation=>{
  const workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot,original=readOwnedBuildInvocationV1(workspace,invocation,args);
  if(resolve(proof.root)!==resolve(original.codeRoot))throw Error("Exact admitted host code root required");
  issueRepositoryScriptProvidersV1(process.env);
  await withRootReceivedPlaygroundV1(root,args,invocation,async()=>{
   const held=rootReceivedPlaygroundV1(invocation);if(!held||held.workspace!==workspace||held.root!==root||!receivedPlaygroundSuccessorV1(invocation,held.cut)||!admitRootReceivedPlaygroundDependenciesV1(invocation))throw Error("Authenticated retained successor child required");
   const bundle=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
   await new ServeScript(bundle,workspace,invocation).runWithReceivedPlaygroundV1([request.variant,"react","prototype"],held.cut,held.control);
  });
 });proof.recheck();}finally{process.argv=prior;}
}

