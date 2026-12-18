import {lstatSync,readFileSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import type {AsyncResource} from "node:async_hooks";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {createIssuedResourceControlV1,createRequestedIssuedResourceControlV1,readIssuedScriptProcessEnvelopeV1,readScriptProcessEnvelope,requireIssuedScriptInvocationV1,withScriptInvocationSignalV1,withScriptProcessEnvelope,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {withHeldMcpCheckoutV1} from "../../../🏗️staging/mcp-checkout.ts";
import {withRepositoryRuntimeEntriesV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import {verifyHeldRuntimeCloneV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts";
import {parseMcpModelReceiverFrameV1,type McpModelRequestV1} from "./🟦️.ts";

const sameRequest=(a:McpModelRequestV1,b:McpModelRequestV1):boolean=>(["version","sourceDigest","catalogDigest","pluginId","cratePath","packageName","mode","target"] as const).every(key=>a[key]===b[key]);

/** 🧬️ Receives the exact held MCP model selection under its verified parent and physical cut. */
export async function receiveHeldMcpModelV1(executionRoot:string,frameText:string,runtimeDigest:string,signal:AbortSignal,bindingDigest:string,parent:ScriptInvocation,birth:AsyncResource):Promise<void>{
 const frame=parseMcpModelReceiverFrameV1(frameText),request=frame.request;requireIssuedScriptInvocationV1(parent);
 const authority=readNativeCallerAuthorityV1(parent.capabilities),caller=authority.original;
 if(authority.role!=="build-orchestration"||!("arguments" in caller)||JSON.stringify(caller.arguments.slice(0,5))!==JSON.stringify(["repo","dev","mcp","stdio","os"])||JSON.stringify(caller.selection)!==JSON.stringify(caller.arguments)||!caller.launches?.some(launch=>JSON.stringify(launch)===JSON.stringify(caller.arguments))||caller.buildMode!==request.mode||runtimeDigest!==request.sourceDigest)throw Error("Exact original MCP model authority required");
 const origin=authority.repositoryRoot;if(authority.originalRoot!==origin||resolve(executionRoot)!==executionRoot||realpathSync(executionRoot)!==executionRoot||resolve(process.cwd())!==executionRoot||realpathSync(process.argv[1]??"")!==realpathSync(join(executionRoot,"📜️script.ts")))throw Error("Exact bound MCP runtime required");
 const path=join(executionRoot,".snapshot.json"),file=lstatSync(path);if(!file.isFile()||file.isSymbolicLink()||file.size>65536)throw Error("Bound runtime receipt required");const receipt=JSON.parse(readFileSync(path,"utf8")) as {origin?:unknown};if(receipt.origin!==origin)throw Error("Exact MCP runtime origin required");
 const sourceRoot=join(checkoutSnapshotBaseV1(origin),checkoutSnapshotIdV1(runtimeDigest)),catalogRoot=resolve(sourceRoot,...frame.catalogPath.split("/")),parentControl=createRequestedIssuedResourceControlV1(createIssuedResourceControlV1(parent,"mcp:model:receive",0),0,signal);
 await withHeldMcpCheckoutV1(origin,parent,parentControl,sourceRoot,async(handle,control)=>{
  await verifyHeldRuntimeCloneV1(origin,executionRoot,runtimeDigest,signal,bindingDigest);
  const {resolveHeldMcpModelRequestV1}=await import("./🛂️selection.ts");const selected=await resolveHeldMcpModelRequestV1(handle,parent,control,catalogRoot,{pluginId:request.pluginId,cratePath:request.cratePath});if(!sameRequest(selected.request,request))throw Error("Exact observed MCP model request required");
  const envelope=readIssuedScriptProcessEnvelopeV1(parent),capabilities={...caller,codeRoot:executionRoot,sourceRoot};const child=readScriptProcessEnvelope({...envelope,capabilities},Date.now());
  await birth.runInAsyncScope(()=>withScriptProcessEnvelope(child,invocation=>withScriptInvocationSignalV1(invocation,AbortSignal.any([signal,parent.control.signal]),async actual=>{
   issueRepositoryScriptProvidersV1(process.env);const compiler=scriptCompilerAdmissionControlV1(actual,"mcp:model",0);await withRepositoryRuntimeEntriesV1(executionRoot,actual,compiler,()=>withHeldMcpCheckoutV1(origin,actual,compiler,sourceRoot,async(childHandle,phase)=>{const checked=await resolveHeldMcpModelRequestV1(childHandle,actual,phase,catalogRoot,{pluginId:request.pluginId,cratePath:request.cratePath},selected.catalog);if(!sameRequest(checked.request,request))throw Error("Exact observed MCP model request required");const [{repositoryCargoNetworkV1},{buildComponentClosureV1}]=await Promise.all([import("@semio-tech/repo-lib/cargo"),import("../../../../../🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts")]);await buildComponentClosureV1(origin,new Set([request.pluginId]),{invocation:actual,facet:"model",network:repositoryCargoNetworkV1(actual,origin),control:compiler,snapshotSources:sourceRoot});}));
  })));
  await verifyHeldRuntimeCloneV1(origin,executionRoot,runtimeDigest,signal,bindingDigest);
 });
}
