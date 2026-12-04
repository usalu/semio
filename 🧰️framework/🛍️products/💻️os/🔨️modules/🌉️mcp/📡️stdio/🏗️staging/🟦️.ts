import {existsSync} from "node:fs";
import {basename,resolve} from "node:path";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "@semio-tech/repo-lib/artifacts";
import {captureCheckoutSnapshotV1,checkoutSnapshotPathV1,holdCheckoutSnapshotV1,requireCheckoutSnapshotRootV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {concurrentEditErrorOfV1,concurrentEditV1,retryOnConcurrentEditV1} from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/🔒️leases/🎛️control/🟦️.ts";
import {repositoryCargoPreparationStorageV1,withRepositoryCargoPreparationV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {prepareCargoWorkspaceInvocation} from "../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {buildAdmittedCargoArtifactsV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import {verifyCapturedCargoArtifactsV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import {scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {CompilerAdmissionControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runOwnedBuildChildInvocationV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
const producer=schema.definitions.Producer.const;
/** 📜️ Identifies the one authored manifest that owns the native MCP publication. */
export const MCP_MANIFEST_REL=producer.manifest;

/** 🏭️ Names the `run` requests of the generated-module owners whose declared products are still missing, so the Rust source admission never meets an ungenerated `#[path]` module. */
export function mcpGeneratedPrerequisiteRequestsV1(repoRoot:string,exists:(path:string)=>boolean=existsSync):readonly (readonly string[])[]{
 return producer.prerequisites.filter(row=>row.produces.some(file=>!exists(resolve(repoRoot,file)))).map(row=>Object.freeze(["run",row.target,"--output=stream"]));
}

/** 🏗️ Builds the fixed native MCP publication through its genuine Original compiler admission, after its generated-module owners have produced their declared files. */
export async function buildMcpArtifactV1(repoRoot:string,invocation:ScriptInvocation,control:CompilerAdmissionControl,diagnostic:(line:string)=>void=line=>void process.stderr.write(line+"\n"),options:Readonly<{snapshotSources?:true}>={}):Promise<void>{
 const authority=options.snapshotSources?readNativeCallerAuthorityV1(invocation.capabilities):undefined;
 if(authority&&(!sameCallerCheckoutV1(authority.original,repoRoot)||authority.original.buildMode!=="release"))throw Error("Original release MCP source authority required");
 for(const request of mcpGeneratedPrerequisiteRequestsV1(repoRoot))await runOwnedBuildChildInvocationV1(repoRoot,request,invocation,control);
 const manifest=resolve(repoRoot,producer.manifest),args=["--package",producer.package,"--bin",producer.binary],build=async(sourceRoot:string)=>{const pinned=sourceRoot!==repoRoot,path=pinned?checkoutSnapshotPathV1({root:sourceRoot,origin:repoRoot},manifest):manifest;await buildAdmittedCargoArtifactsV1(path,args,repoRoot,{producer:"artifact",invocation,control,diagnostic,environment:scriptInvocationEnvironment(invocation,process.env),consume:verifyCapturedCargoArtifactsV1,sourcesRecord:producer.sourcesRecord,...pinned?{sourceRoot,liveSourceOrigin:{workspace:repoRoot,control}}:{}});};
 if(!authority)return build(repoRoot);
 if(authority.sourceRoot!==repoRoot){await requireCheckoutSnapshotRootV1(authority.sourceRoot,repoRoot);await holdCheckoutSnapshotV1(repoRoot,basename(authority.sourceRoot));return build(authority.sourceRoot);}
 const storage=repositoryCargoPreparationStorageV1(repoRoot,authority.codeRoot),environment=scriptInvocationEnvironment(invocation,{...process.env,SEMIO_CARGO_PREPARATION_STORAGE:JSON.stringify(storage)});
 await withRepositoryCargoPreparationV1(repoRoot,repoRoot,invocation,control,environment,(bounded,phase)=>prepareCargoWorkspaceInvocation(storage,repoRoot,["build","--manifest-path",manifest,...args],repoRoot,bounded,phase.leaseControl));
 return retryOnConcurrentEditV1("build",async()=>{try{const report=(message:string)=>{checkResourceLeaseControl(control);diagnostic("[mcp-source] "+message);};const snapshot=await captureCheckoutSnapshotV1({workspace:repoRoot,signal:control.signal,onProgress:event=>report(event.text),onEvent:report});return await build(snapshot.root);}catch(error){const change=concurrentEditErrorOfV1(error);if(change)throw concurrentEditV1(change.reason,change.path,change.message,"build");throw error;}},{signal:control.signal});
}
