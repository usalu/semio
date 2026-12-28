import type { ScriptInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { basename, dirname, join, relative } from "node:path";
import { verifyCapturedCargoArtifactsV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import { stageVerifiedArtifactsV1 } from "../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import { repositoryLeaseDirectoryV1 } from "../../📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";

import { resolveMcpBin } from "../../📚️library/📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../📚️library/📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { resolve as scriptDirectoryResolve } from "node:path";

const SCRIPT_DIR = scriptDirectoryResolve(import.meta.dirname, "");

const MODULE_DIR = SCRIPT_DIR;

type BuildContext = Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation; control?: ResourceLeaseControl }>;

/** 🏃️ Builds the native repository command without a dependency on the project graph. */
export async function runBuildScript(context:BuildContext):Promise<void> {
  const {invocation,repoRoot}=context,control=context.control??scriptCompilerAdmissionControlV1(invocation,"repo:build",0);
  const mode=readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode;
  checkResourceLeaseControl(control);
  const [{automaticInstallRefusedV1},{fleetFetchContextV1:heldContextV1}]=await Promise.all([import("../../📚️library/🏗️build/✋️holds/📤️publication/🟦️.ts"),import("../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts")]);
  if(automaticInstallRefusedV1(repoRoot,heldContextV1(process.env,repoRoot).storeRoot!==undefined,line=>console.log(line),process.env))return;
  if(mode==="release"){
    const {buildFrozenRepoReleaseV1}=await import("./🔨️build/📦️release/🟦️.ts");
    return buildFrozenRepoReleaseV1({workspace:repoRoot,invocation,control});
  }
  const binary=resolveMcpBin(repoRoot,mode);
  const {buildRepositoryCargoArtifacts,repositoryCargoNetworkV1,withRepositoryPublishedCargoExecutableV1}=await import("../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
  const manifest=join(repoRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml"),name=process.platform==="win32"?"repo.exe":"repo";
  const {projectRepoUiRustInputsV1,publishRepoUiRustInputsV1}=await import("./🔨️build/🎚️ui-inputs/🟦️.ts");
  checkResourceLeaseControl(control);
  publishRepoUiRustInputsV1(repoRoot,projectRepoUiRustInputsV1(repoRoot),()=>checkResourceLeaseControl(control));
  const frontendName=basename(binary),relativeManifest=relative(repoRoot,manifest);
  const [{sourceClosureDigestV1},{shareBuiltArtifactsV1,builtArtifactsIdentityV1},{fleetFetchContextV1}]=await Promise.all([import("../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🔏️source-closure/🟦️.ts"),import("../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts"),import("../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts")]);
  await shareBuiltArtifactsV1({kind:"native-repo",name:`repo-${mode}`,sourceClosure:sourceClosureDigestV1(repoRoot,relativeManifest,"Cargo.lock",()=>checkResourceLeaseControl(control)).digest,identity:builtArtifactsIdentityV1(repoRoot,["rust-toolchain.toml",".cargo/config.toml"]),base:dirname(binary),artifacts:[frontendName],executables:[frontendName],publication:{owner:`${MODULE_DIR}:native:${mode}`,leaseDirectory:repositoryLeaseDirectoryV1(repoRoot),control},context:fleetFetchContextV1(process.env,repoRoot),say:line=>console.log(line)},async()=>{
   await buildRepositoryCargoArtifacts(manifest,["--bin","repo"],repoRoot,{producer:"artifact",invocation,control,network:repositoryCargoNetworkV1(invocation,repoRoot),consume:verifyCapturedCargoArtifactsV1,deliverables:[name]});
   await withRepositoryPublishedCargoExecutableV1(manifest,name,repoRoot,mode,invocation,control,async(artifact,reader)=>{
     await stageVerifiedArtifactsV1(dirname(binary),`${MODULE_DIR}:native:${mode}`,new Map([[frontendName,artifact.path]]),new Map([[frontendName,artifact.receipt.digest]]),{leaseDirectory:repositoryLeaseDirectoryV1(repoRoot),control:reader});
   });
  });
}

