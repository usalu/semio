import {withOrdinaryDescriptorLaneV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📸️ordinary-lane/🟦️.ts";
import {existsSync} from "node:fs";
import {resolve} from "node:path";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "@semio-tech/repo-lib/artifacts";
import {captureCheckoutSnapshotV1,checkoutSnapshotPathV1,withExistingCheckoutSnapshotV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {concurrentEditErrorOfV1,concurrentEditV1,retryOnConcurrentEditV1} from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/🔒️leases/🎛️control/🟦️.ts";
import {repositoryCargoPreparationStorageV1,withRepositoryCargoPreparationV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {recheckPendingCargoPreparationBatchV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts";
import {withPreparedNativeCargoBatchV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import {buildAdmittedCargoArtifactsV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import {verifyCapturedCargoArtifactsV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import {scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {CompilerAdmissionControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {capturedCargoExecutableReceiptV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📦️acquisition/🧾️receipt/🟦️.ts";
import {runOwnedBuildChildInvocationV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import {requireHeldMcpCheckoutV1,type HeldMcpCheckoutV1} from "./mcp-checkout.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
const producer=schema.definitions.Producer.const;
/** 📜️ Identifies the one authored manifest that owns the native MCP publication. */
export const MCP_MANIFEST_REL=producer.manifest;

/** 🏭️ Names the `run` requests of the generated-module owners whose declared products are still missing, so the Rust source admission never meets an ungenerated `#[path]` module. */
export function mcpGeneratedPrerequisiteRequestsV1(repoRoot:string,exists:(path:string)=>boolean=existsSync):readonly (readonly string[])[]{
 return producer.prerequisites.filter(row=>row.produces.some(file=>!exists(resolve(repoRoot,file)))).map(row=>Object.freeze(["run",row.target,"--output=stream"]));
}

/** 🧰️ Produces missing generated inputs from their declared owners before a checkout cut. */
export async function prepareMcpGeneratedSourcesV1(repoRoot:string,invocation:ScriptInvocation,control:CompilerAdmissionControl):Promise<void>{
 for(const request of mcpGeneratedPrerequisiteRequestsV1(repoRoot))await runOwnedBuildChildInvocationV1(repoRoot,request,invocation,control);
}

/** 🔒️ Holds and rechecks the prepared Cargo workspace across the checkout capture. */
export async function withPreparedMcpArtifactSourcesV1<T>(repoRoot:string,invocation:ScriptInvocation,control:CompilerAdmissionControl,capture:(control:CompilerAdmissionControl)=>Promise<T>):Promise<T>{
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);
 if(!sameCallerCheckoutV1(authority.original,repoRoot)||authority.original.buildMode!=="release")throw Error("Original release authority required to capture MCP sources");
 const storage=repositoryCargoPreparationStorageV1(repoRoot,authority.codeRoot),environment=scriptInvocationEnvironment(invocation,{...process.env,SEMIO_CARGO_PREPARATION_STORAGE:JSON.stringify(storage)});
 const selection={manifest:cargoWorkspaceForManifest(repoRoot,producer.manifest).manifest,packages:[producer.package]};
 return withRepositoryCargoPreparationV1(repoRoot,repoRoot,invocation,control,environment,(_bounded,phase)=>
  withPreparedNativeCargoBatchV1(repoRoot,[selection],invocation,storage,phase,async(held,batch)=>{
   const snapshot=await capture(phase.leaseControl);
   await recheckPendingCargoPreparationBatchV1(batch,held,phase.leaseControl);
   return snapshot;
  }));
}

/** 🏗️ Builds the fixed native MCP publication through its genuine Original compiler admission, after its generated-module owners have produced their declared files. */
export async function buildMcpArtifactV1(repoRoot:string,invocation:ScriptInvocation,control:CompilerAdmissionControl,diagnostic:(line:string)=>void=line=>void process.stderr.write(line+"\n"),options:Readonly<{snapshotSources?:true;checkout?:HeldMcpCheckoutV1;built?:(digest:string)=>void}>={}):Promise<void>{
 const issuedSource=(invocation.capabilities as Readonly<{sourceRoot?:unknown}>|undefined)?.sourceRoot;
 const authority=options.snapshotSources||issuedSource!==undefined?readNativeCallerAuthorityV1(invocation.capabilities):undefined;
 if(authority&&!sameCallerCheckoutV1(authority.original,repoRoot))throw Error("Original MCP source authority required");
 const manifest=resolve(repoRoot,producer.manifest),args=["--package",producer.package,"--bin",producer.binary];
 const build=async(sourceRoot:string,verifyLiveOrigin=false,artifactLaneOrdinary?:unknown)=>{
  const pinned=sourceRoot!==repoRoot,path=pinned?checkoutSnapshotPathV1({root:sourceRoot,origin:repoRoot},manifest):manifest;
  await buildAdmittedCargoArtifactsV1(path,args,repoRoot,{producer:"artifact",invocation,control,diagnostic,environment:scriptInvocationEnvironment(invocation,process.env),consume:options.built===undefined?verifyCapturedCargoArtifactsV1:async capture=>{await verifyCapturedCargoArtifactsV1(capture);options.built!((await capturedCargoExecutableReceiptV1(capture,producer.binary+(process.platform==="win32"?".exe":""))).digest);},sourcesRecord:producer.sourcesRecord,...pinned?{sourceRoot}:{},...artifactLaneOrdinary===undefined?{}:{artifactLaneOrdinary},...verifyLiveOrigin?{liveSourceOrigin:{workspace:repoRoot,control}}:{}});
 };
 const buildCut=async(sourceRoot:string,sourceDigest:string)=>{
  checkResourceLeaseControl(control);
  if(mcpGeneratedPrerequisiteRequestsV1(sourceRoot).length)throw Error("Issued MCP checkout snapshot is missing generated prerequisites");
  await withOrdinaryDescriptorLaneV1(repoRoot,sourceRoot,sourceDigest,invocation,control,lane=>build(sourceRoot,false,lane));
 };
 if(options.checkout){
  const cut=requireHeldMcpCheckoutV1(options.checkout,invocation,control);
  if(cut.workspace!==resolve(repoRoot)||options.snapshotSources||issuedSource!==undefined&&authority!.sourceRoot!==cut.sourceRoot)throw Error("Exact held MCP checkout required");
  return buildCut(cut.sourceRoot,cut.sourceDigest);
 }
 if(authority&&resolve(authority.sourceRoot)!==resolve(repoRoot))return withExistingCheckoutSnapshotV1(repoRoot,authority.sourceRoot,control.signal,cut=>buildCut(cut.root,cut.digest));
 await prepareMcpGeneratedSourcesV1(repoRoot,invocation,control);
 if(!options.snapshotSources)return build(repoRoot);
 return retryOnConcurrentEditV1("build",async()=>{try{const report=(message:string)=>{checkResourceLeaseControl(control);diagnostic("[mcp-source] "+message);};const snapshot=await withPreparedMcpArtifactSourcesV1(repoRoot,invocation,control,phase=>captureCheckoutSnapshotV1({workspace:repoRoot,signal:phase.signal,settle:false,onProgress:event=>report(event.text),onEvent:report}));return await build(snapshot.root,true);}catch(error){const change=concurrentEditErrorOfV1(error);if(change)throw concurrentEditV1(change.reason,change.path,change.message,"build");throw error;}},{signal:control.signal});
}
