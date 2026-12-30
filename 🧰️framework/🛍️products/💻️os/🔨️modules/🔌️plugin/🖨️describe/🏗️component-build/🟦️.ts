import { requireHostPlatformBuildArgumentsV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import {ensureFreshDescriptorEmitterV1} from "../🛠️emitter/🟦️.ts";
import {receivedDescriptorEmitterReleaseRequestV1} from "../🛠️emitter/🤝️release-handoff/🟦️.ts";
import {verifyCapturedCargoArtifactsV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { resolveTestLevel } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { buildBudgetMs } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { existsSync, lstatSync } from "node:fs";
import { join } from "node:path";
import { cargoTargetDirectory, devToolingEnv, resolveWorkspaceBin, runCmd } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { runAdmittedCargoPackageTestsV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { BundleScript } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { COMPONENT_TARGET, type ComponentProfileV1 } from "../🏷️component-receipt/🟦️.ts";
import { recordStoreContentV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";
import { artifactReceiptLocationV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧾️receipt-path/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { descriptorEmitterBinaryNameV1, descriptorEmitterRequestV1, readDescriptorEmitterIntentV1 } from "../🛠️emitter/📋️contract/🟦️.ts";
export const CRATE_NAME = "semio-plugin-describe";
export const DESCRIPTOR_PACK_FILENAME = "🛂️.descriptor.semio";
export const DESCRIPTOR_JSON_FILENAME = "🔣️.json";
export const FRESH_DESCRIPTOR_MAX_BYTES = 4 * 1024 * 1024;
export const FRESH_IO_CHUNK_BYTES = 64 * 1024;

export class DescriptorBuildScript extends BundleScript {
  async run(segments:string[]): Promise<void> {
    requireHostPlatformBuildArgumentsV1(segments,process.platform);
    const release=receivedDescriptorEmitterReleaseRequestV1(process.env,this.invocation);
    await ensureFreshDescriptorEmitterV1(this.repoRoot,this.invocation,scriptCompilerAdmissionControlV1(this.invocation,"descriptor:build",0),undefined,release);
  }
}

/** 🧾️ `release-tool`: the release graph's emitter task. It builds exactly as `build` does and then records the published emitter, whether it was just built or kept as fresh, into the store receipt the task declares, so a worker's emitter reaches the coordinator through the fleet content store. */
export class DescriptorReleaseToolScript extends DescriptorBuildScript {
  async run(segments:string[]): Promise<void> {
    await super.run(segments);
    const intent=readDescriptorEmitterIntentV1({version:1,mode:readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode,platform:process.platform}),request=descriptorEmitterRequestV1(repositoryCachePartitionRootDataV1(this.repoRoot,"products"),intent);
    const publication=artifactReceiptLocationV1(this.invocation.capabilities,this.repoRoot,request.path,"products");
    await recordStoreContentV1({workspaceRoot:publication.workspace,paths:[publication.path],executablePaths:[join(publication.path,descriptorEmitterBinaryNameV1(intent))]});
  }
}

export class DescriptorTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runAdmittedCargoPackageTestsV1([CRATE_NAME], this.repoRoot, this.invocation, rest);
  }
}

export function freshWasmArtifactSize(path: string, maximum: number, label: string): number {
  const info = lstatSync(path);
  if (!info.isFile() || info.isSymbolicLink() || !Number.isSafeInteger(info.size) || info.size < 1 || info.size > maximum)
    throw new Error(`${label} file bound: byteLength=${info.size} maximum=${maximum}`);
  return info.size;
}

export function cargoTargetRoot(repoRoot: string): string {
  return cargoTargetDirectory(repoRoot);
}

/** 🎯️ The uplifted artifact cargo writes for `packageName` under one component profile, resolved through
 * the same {@link cargoTargetRoot} every repository build publishes through. */
export function pluginWasmArtifactPath(repoRoot: string, packageName: string, profile: ComponentProfileV1, targetRoot = cargoTargetRoot(repoRoot)): string {
  return join(targetRoot, COMPONENT_TARGET, profile, `${packageName.replace(/-/g, "_")}.wasm`);
}

/** 🧬 Extracts the first core module from the exact component with jco's independent parser. */
export function extractPluginCore(repoRoot: string, component: string, outDir: string, baseName: string, budgetMs = buildBudgetMs()): string {
  const jco = resolveWorkspaceBin("@bytecodealliance/jco", repoRoot);
  if (!jco) throw new Error("missing @bytecodealliance/jco workspace binary; run bun install");
  runCmd("node", [jco, "transpile", component, "-o", outDir, "--name", baseName, "--map", "semio:framework/pure=./pure.js", "--map", "semio:framework/host-async=./host-async.js"], {
    cwd: repoRoot,
    env: devToolingEnv(),
    budgetMs,
  });
  const core = join(outDir, `${baseName}.core.wasm`);
  if (!existsSync(core)) throw new Error(`jco did not extract ${core}`);
  return core;
}
