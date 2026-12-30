#!/usr/bin/env repo
import { basename, dirname, join, relative } from "node:path";
import { recordStoreContentV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";
import { artifactReceiptLocationV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧾️receipt-path/🟦️.ts";
import { decodeCargoProvenanceV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { withCapturedCargoArtifactsTaskV1, withCapturedCargoCompilationTaskV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import { buildAdmittedCargoArtifactsV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { requestedCompilerAdmissionControlV1, scriptCompilerAdmissionControlV1, type CompilerAdmissionControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildBudgetMs } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { BundleScript, ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, requireIssuedResourceControlInvocationV1, requireIssuedScriptInvocationV1, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { buildRepositoryCargoArtifacts, repositoryCargoNetworkV1, requireHostPlatformBuildArgumentsV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { readNativeCallerAuthorityV1, stageRepositoryArtifacts, withArtifactDestinationTaskV1, withArtifactScratchV1, withRepositoryArtifactDestinationV1,requireNativeCallerCheckoutV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { nativeTranspileBinaryNameV1, nativeTranspileBinaryV1, nativeTranspilePublicationPathV1, nativeTranspileRequiresBuildV1 } from "./🟦️.ts";
import {withExistingCheckoutSnapshotV1,requireCheckoutSnapshotRootV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import compilerInventory from "@semio-tech/process/artifacts/publication/sources/schema.json";
import {fileDigest} from "../../📦️distribution/📋️inventory/🟦️.ts";

const retainedNativeTranspileOwnerV1="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/Cargo.toml";
const configureRetainedCompilationBytesV1=compilerInventory.properties.maximumRetainedCompilationBytes.const;

export type RetainedNativeTranspileV1=Readonly<{path:string;sha256:string;observationSha256:string;control:CompilerAdmissionControl;recheck():Promise<void>}>;

/** 🧰️ Lends the actual completed native transpiler from the selected managed release cut. */
export async function withRetainedNativeTranspileV1<T>(workspace:string,invocation:ScriptInvocation,control:CompilerAdmissionControl,sourceRoot:string,body:(tool:RetainedNativeTranspileV1)=>Promise<T>):Promise<T>{
  requireIssuedResourceControlInvocationV1(control,invocation);
  const authority=readNativeCallerAuthorityV1(invocation.capabilities);
  requireNativeCallerCheckoutV1(authority,workspace,"orchestration.native-transpile-workspace-refused");
  if(authority.original.buildMode!=="release"||typeof body!=="function")throw Error("Actual retained release transpiler consumer required");
  return withExistingCheckoutSnapshotV1(workspace,sourceRoot,control.signal,async snapshot=>{
    const manifest=join(snapshot.root,retainedNativeTranspileOwnerV1),name=nativeTranspileBinaryNameV1(process.platform);
    let result:Readonly<{value:T}>|undefined;
    await buildRepositoryCargoArtifacts(manifest,["--bin","semio-native-transpile"],workspace,{producer:"artifact",sourceRoot:snapshot.root,invocation,network:repositoryCargoNetworkV1(invocation,workspace),control,retainCompilationBytes:configureRetainedCompilationBytesV1,retainConsumedSources:true,consume:capture=>withCapturedCargoArtifactsTaskV1(capture,view=>withCapturedCargoCompilationTaskV1(capture,async compilation=>{
      if(result)throw Error("Exactly one retained transpiler capture required");
      const {origin}=compilation,record=decodeCargoProvenanceV1(compilation.observation),path=view.files.get(name);
      if(view.owner!==retainedNativeTranspileOwnerV1||view.observation!==compilation.observation||view.observationSha256!==compilation.observationSha256||origin.mode!=="release"||origin.workspace!==snapshot.root||origin.cwd!==snapshot.root||origin.manifest!==manifest||record.cwd!==origin.cwd||record.manifest!==manifest||record.status!==0||record.cancelled||!path)throw Error("Exact completed retained transpiler capture required");
      const sha256=await fileDigest(path,view.control.signal),outputs=record.units.filter(unit=>unit.message.manifest_path===manifest).flatMap(unit=>unit.artifacts.filter(output=>output.stagedPath&&basename(output.stagedPath)===name));
      if(outputs.length!==1||outputs[0]!.sha256!==sha256||outputs[0]!.stagedSha256!==sha256)throw Error("Retained transpiler compiler output differs from captured bytes");
      let live=true;
      const recheck=async()=>{if(!live)throw Error("Retained transpiler borrow has settled");if((await requireCheckoutSnapshotRootV1(snapshot.root,workspace)).digest!==snapshot.digest)throw Error("Retained transpiler source changed");await view.recheck();await compilation.recheck();};
      try{await recheck();const value=await body(Object.freeze({path,sha256,observationSha256:view.observationSha256,control:view.control,recheck}));await recheck();result=Object.freeze({value});}
      finally{live=false;}
    }))});
    if(!result)throw Error("Actual retained transpiler consumer did not complete");
    return result.value;
  });
}

async function buildNativeTranspileV1(workspace: string, invocation: ScriptInvocation, platform: string, control: CompilerAdmissionControl = scriptCompilerAdmissionControlV1(invocation, "cargo:build", buildBudgetMs()), sourceRoot: string = workspace, artifactSourceCut?:unknown, artifactLaneOrdinary?:unknown): Promise<void> {
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  requireNativeCallerCheckoutV1(authority,workspace,"orchestration.native-transpile-workspace-refused");
  const name = nativeTranspileBinaryNameV1(platform);
  const destination = nativeTranspilePublicationPathV1(workspace, authority.original.buildMode, platform);
  await buildAdmittedCargoArtifactsV1(join(sourceRoot, relative(findWorkspaceRoot(import.meta.dirname), import.meta.dirname), "Cargo.toml"), ["--bin", "semio-native-transpile"], workspace, {
    producer: "artifact",
    sourceRoot,
    ...(artifactSourceCut===undefined?{}:{artifactSourceCut}),
    ...(artifactLaneOrdinary===undefined?{}:{artifactLaneOrdinary}),
    invocation,
    control,
    consume: capture => withCapturedCargoArtifactsTaskV1(capture, async view => {
      const observation = decodeCargoProvenanceV1(view.observation);
      if (observation.status !== 0 || observation.cancelled) throw new Error("Completed native-transpile Cargo observation required");
      const executable = view.files.get(name);
      if (!executable) throw new Error(`cargo built no ${name} executable`);
      const mode = authority.original.buildMode;
      await withRepositoryCacheStoreV1(workspace, "products", invocation, view.control, (store, storePhase) => withArtifactScratchV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: storePhase, request: { version: 1, mode, owner: "browser/tools/native-transpile" } }, scratch => withArtifactDestinationTaskV1(scratch, invocation, async sink => {
        await view.recheck();
        await withRepositoryArtifactDestinationV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: sink.control, directory: dirname(destination) }, target => stageRepositoryArtifacts(target, "native-transpile", new Map([[name, executable]])));
      })));
      console.log(destination);
    }),
  });
}

/** 🥾️ Ensures the playground's actual build mode has a runnable native transpiler before component admission. */
export async function ensureNativeTranspileV1(workspace: string, invocation: ScriptInvocation, control: CompilerAdmissionControl, environment: Readonly<Record<string, string | undefined>> = process.env, sourceRoot: string = workspace, artifactSourceCut?:unknown, artifactLaneOrdinary?:unknown): Promise<void> {
  const mode = readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode;
  const platform = process.platform;
  if (!nativeTranspileRequiresBuildV1(workspace, mode, environment, platform)) return;
  await buildNativeTranspileV1(workspace, invocation, platform, requestedCompilerAdmissionControlV1(control, buildBudgetMs()), sourceRoot, artifactSourceCut, artifactLaneOrdinary);
  nativeTranspileBinaryV1(workspace, mode, environment, platform);
}

/** 🧾️ Records the complete staged compiler directory for release-tool collection. */
export async function recordPublishedNativeTranspileV1(workspace: string, invocation: ScriptInvocation, platform: string, environment: Readonly<Record<string, string | undefined>> = process.env): Promise<void> {
  requireIssuedScriptInvocationV1(invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  requireNativeCallerCheckoutV1(authority, workspace, "orchestration.native-transpile-workspace-refused");
  const executable = nativeTranspilePublicationPathV1(workspace, authority.original.buildMode, platform);
  const publication = artifactReceiptLocationV1(invocation.capabilities, workspace, dirname(executable), "products");
  await recordStoreContentV1({ workspaceRoot: publication.workspace, environment, paths: [publication.path], executablePaths: [join(publication.path, basename(executable))] });
}

/** 🏗️ Builds the native transpile in-process under the received script invocation and stages the executable beside the other browser tools.
 * @see {@link ./🟦️.ts} */
class NativeTranspileBuildScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const platform = segments.length ? requireHostPlatformBuildArgumentsV1(segments, process.platform) : process.platform;
    await buildNativeTranspileV1(this.repoRoot, this.invocation, platform, undefined, this.implementationRoot);
    if (segments.length > 0) await recordPublishedNativeTranspileV1(this.repoRoot, this.invocation, platform);
  }
}

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => (new ScriptRouter(import.meta.dirname).register("build", NativeTranspileBuildScript)).run(process.argv.slice(2), original));
