import type {ArtifactPublicationOptions} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {captureBrowserReceiptV1,verifyInspectedBrowserReceiptV1} from "../🧾️browser-receipt/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "../../../📦️model/📸️provenance/🟦️.ts";
import {requireRetainedBrowserModelV1,type RetainedBrowserModelV1} from "../../../📦️model/👓️reading/🟦️.ts";
import {requireRetainedBrowserAdmissionV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/💽️admission/🟦️.ts";
import {requirePreparedComponentCutV1,requirePreparedComponentDependencyRootV1,requirePreparedComponentCutDeclarationV1,requirePreparedComponentFactoryRostersV1,type PreparedComponentCutV1} from "../../../🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
import {requireRetainedBrowserSourceV1,requireRetainedBrowserSourcePlanV1,type RetainedBrowserSourceV1} from "../../../🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts";
import { admitTranspileReceiptV1, verifyPublishedCoresV1, type TranspileObservationV1, type TranspileReceiptV1 } from "../🧾️transpile-receipt/🟦️.ts";
import { stageKeyDigestV1, type StageFileV1, type StageKeyV1, type StageResultV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { stageMemoryBytesV1, type StageMemoryV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/🟦️.ts";
import { wasmTranspileInputIdentityV1, withDebugStrippedTranspileInputV1 } from "../🪶️strip-debug/🟦️.ts";
import { withRepositoryArtifactV1, withRepositoryArtifactTaskV1, withRepositoryArtifactGroupV1, withRepositoryArtifactGroupTaskV1, readNativeCallerAuthorityV1, withArtifactScratchV1, withArtifactDestinationTaskV1, withRepositoryArtifactDestinationV1, stageRepositoryArtifacts,sameCallerCheckoutV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {withArtifactDescriptorSlotV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/📥️sources/🟦️.ts";
import { artifactsStorageSchema as publicationSchema } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {copyFile} from "node:fs/promises";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { checkResourceLeaseControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { terminateOwnedChildTree } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { scriptCompilerAdmissionControlV1, compilerCapacityWorkerCountV1, compilerAdmissionBudgetV1, requestedCompilerAdmissionControlV1, type CompilerAdmissionControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";

import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import {isDeepStrictEqual} from "node:util";
import { copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, isAbsolute, join, posix, relative, sep } from "node:path";
import { BundleScript } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { componentModuleOwnerV1, MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY, moduleDirectoryName } from "../../../📇️registry/📦️deployment/🟦️.ts";
import type { ComponentSourceOwnerV1 } from "@semio-tech/plugin-registry/discovery";
import { builtPluginModulesRootIn } from "../../../../🧑‍💻dev/📦️packages/🟦️typescript/♻️activation/🟦️.ts";
import { COMPONENT_PROFILE_POLICIES, COMPONENT_RECEIPT_FILE,encodeComponentReceiptV1, readComponentReceiptV1, type ComponentDeliverableV1, type ComponentReceiptV1 } from "../../../🖨️describe/🏷️component-receipt/🟦️.ts";
import { COMPONENT_SOURCES_FILE, encodeComponentSourcesV1, type ComponentSourcesV1 } from "../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../../../📇️registry/✅️catalog-verification/🟦️.ts";
import { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } from "../../🛂️descriptor/🟦️.ts";
import { artifactFiles, fileDigest,readArtifactBytesV1 } from "../../📦️distribution/📋️inventory/🟦️.ts";
import { ensureGuestSlimTypstFontsAt } from "../🔤️guestslim-fonts/🟦️.ts";
import { ensurePreview2ShimVendorAt,requirePreview2DependencyIdentityV1 } from "../🩹️preview2-shim-patches/🟦️.ts";
import { hostShimSource } from "../🪢️host-shim-source/🟦️.ts";
import { MAXIMUM_OPTIMIZED_CORE_BYTES_V1, optimizePluginCoreModuleAsync, pluginCoreExtentV1, pluginCoreModuleFilesV1, pluginWasmOptToolV1 } from "../🪶️wasm-opt/🟦️.ts";
import { componentCoreExtentsV1, requireComponentCoreBoundsV1 } from "../📏️core-bounds/🟦️.ts";
import { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } from "../🧾️contract/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../🌉️component-bridge-source/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../🕸️imports/🟦️.ts";
import { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } from "../🟦️.ts";
import { nativeTranspileArgsV1, nativeTranspileBinaryV1, PLUGIN_COMPONENT_IMPORT_MAPS_V1 } from "../🦀️native-transpile/🟦️.ts";
import { rewriteJcoAsyncResultLiftingAt, rewriteJcoComponentFactoryAt } from "../🧬️jco-module-rewrites/🟦️.ts";
import { shardWorkerSource } from "../🧵️shard-worker-source/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { STAGE_CACHE_POLICY_V1, stageCacheV1, type StageCacheV1, type StageRemoteV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import { startToolV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";

/** ⏱️ Upper bound of one guest `describe()` probe over a transpiled module. */
const DESCRIPTOR_PROBE_BUDGET_MS = 120_000;

/** 📏️ Upper bound of one probe's base64 descriptor answer. */
const DESCRIPTOR_PROBE_MAX_OUTPUT_BYTES = 12 * 1024 * 1024;

/** 📦️ `support`: stages the vendor shims, the shard worker and the packed fonts every module of the one plugin-modules root shares. */
export class SupportScript extends BundleScript {
  async run(args: string[],onPublished?:ArtifactPublicationOptions["onPublished"]): Promise<void> { return this.support(args,undefined,undefined,undefined,undefined,onPublished); }

  async runWithSourceCutV1(args: string[], cut: unknown): Promise<void> {
    const {requireReceivedPlaygroundCutV1}=await import(new URL("../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts",import.meta.url).href);
    const held=requireReceivedPlaygroundCutV1(this.invocation, cut);
    return this.support(args,held,()=>{requireReceivedPlaygroundCutV1(this.invocation,cut);});
  }

  async runWithPreparedComponentCutV1(args:string[],proof:PreparedComponentCutV1,control:CompilerAdmissionControl):Promise<void>{
    const held=requirePreparedComponentCutV1(proof,this.invocation,control);
    const dependencyRoot=requirePreparedComponentDependencyRootV1(proof,this.invocation,control);
    return this.support(args,held,()=>{requirePreparedComponentCutV1(proof,this.invocation,control);},control,dependencyRoot);
  }

  private async support(args: string[], cut?: Readonly<{sourceRoot:string;sourceDigest:string}>, check:()=>void = ()=>{}, control?:CompilerAdmissionControl, dependencyRoot?:string,onPublished?:ArtifactPublicationOptions["onPublished"]): Promise<void> {
    if (args.length !== 0) throw new Error("Usage: support");
    check();
    const sourceCut=cut===undefined?undefined:{version:1 as const,sourceDigest:cut.sourceDigest},sourceRoot=cut?.sourceRoot??this.repoRoot;
    const mode=readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode,phase=control??scriptCompilerAdmissionControlV1(this.invocation,"browser:support",0);
    await withRepositoryCacheStoreV1(this.repoRoot,"dependencies",this.invocation,phase,(_store,storePhase)=>withRepositoryCacheStoreV1(this.repoRoot,"products",this.invocation,storePhase,(store,storePhase)=>withArtifactScratchV1({workspace:this.repoRoot,invocation:this.invocation,storage:store.storage,control:store.control,phaseControl:storePhase,request:{version:1,mode,owner:"browser/support"}},token=>withArtifactDestinationTaskV1(token,this.invocation,async sink=>{
      const vendor=join(sink.directory,"vendor"),shard=join(sink.directory,"shard"),root=builtPluginModulesRootIn(this.repoRoot,mode,sourceCut);
      check();if(dependencyRoot)requirePreview2DependencyIdentityV1(sourceRoot,dependencyRoot);ensurePreview2ShimVendorAt(vendor,dependencyRoot??sourceRoot);mkdirSync(shard);writeFileSync(join(shard,SHARD_WORKER_FILE),shardWorkerSource());
      for(const[directory,owner,source]of[[PREVIEW2_VENDOR_RELATIVE,"browser-support:preview2",vendor],[MODULE_SHARD_DIRECTORY,"browser-support:shard",shard]]as const){check();await withRepositoryArtifactDestinationV1({workspace:this.repoRoot,invocation:this.invocation,storage:store.storage,control:store.control,phaseControl:sink.control,directory:join(root,directory)},destination=>stageRepositoryArtifacts(destination,owner,artifactFiles(source),onPublished?{onPublished}:undefined));}
      check();console.log("Browser support: canonical selected-mode vendor shims and shard worker published");
    }))));
  }
}


/** 🔎️ Runs the transpiled module's own `describe()` under JSPI and returns the semantic descriptor bytes it answers. */
async function probeModuleDescriptor(module: string, repoRoot: string, control: CompilerAdmissionControl, environment: Readonly<Record<string, string | undefined>> = process.env): Promise<Uint8Array> {
  const phase = requestedCompilerAdmissionControlV1(control, DESCRIPTOR_PROBE_BUDGET_MS);
  const budget = compilerAdmissionBudgetV1(phase);
  const child = startToolV1("node", [`--v8-pool-size=${compilerCapacityWorkerCountV1(environment)}`, "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, module], { cwd: repoRoot, env: { ...environment, UV_THREADPOOL_SIZE: String(compilerCapacityWorkerCountV1(environment)) }, signal: control.signal, timeout: budget, killSignal: "SIGTERM", stdio: ["ignore", "pipe", "pipe"] });
  const terminate = (): void => terminateOwnedChildTree(child);
  control.signal.addEventListener("abort", terminate, { once: true });
  const deadline = setTimeout(terminate, budget);
  let stdout = "", stderr = "";
  child.stdout.setEncoding("utf8").on("data", (chunk: string) => { stdout += chunk; if (stdout.length > DESCRIPTOR_PROBE_MAX_OUTPUT_BYTES) child.kill(); });
  child.stderr.setEncoding("utf8").on("data", (chunk: string) => { stderr = (stderr + chunk).slice(-8192); });
  let status: number | null, failure: unknown;
  try { status = await new Promise<number | null>(accept => { child.once("error", error => { failure = error; }); child.once("close", accept); }); } finally { clearTimeout(deadline); control.signal.removeEventListener("abort", terminate); }
  checkResourceLeaseControl(phase);
  if (failure !== undefined) throw failure;
  if (status !== 0) throw new Error(`module describe() probe failed (${status}): ${stderr}`);
  const base64 = stdout.trim();
  if (!/^[A-Za-z0-9+/]+={0,2}$/u.test(base64)) throw new Error("module describe() probe answered no base64 descriptor");
  return Buffer.from(base64, "base64");
}

/** 🧺️ The private state one component module is materialized in: its source identity, the deliverable the module is built from, the stage cache and a
 * private work directory. */
export type ComponentModuleWorkV1 = Readonly<{ invocation:ScriptInvocation; repoRoot: string; preparedCut?:PreparedComponentCutV1; retainedBrowserSource?:RetainedBrowserSourceV1; retainedBrowserModel?:RetainedBrowserModelV1; target: ComponentSourceOwnerV1; deliverable: ComponentDeliverableV1; cache: StageCacheV1; work: string; environment?: Readonly<Record<string, string | undefined>>; control: CompilerAdmissionControl; memory?: StageMemoryV1 }>;

/** 📂️ Selects private factory paths as data; publication still requires its held source proof. */
export function factoryBrowserLayoutV1(root:string,manifest:string):Readonly<{directory:string;receiptDirectory:string;owner:string}>{
 if(!isAbsolute(root)||!manifest.endsWith("/Cargo.toml")||manifest.startsWith("/")||manifest.split("/").some(part=>!part||part==="."||part==="..")||/[\\:\u0000-\u001f\u007f]/u.test(manifest))throw Error("Canonical factory layout required");
 const key=createHash("sha256").update(manifest).digest("hex").slice(0,24);return Object.freeze({directory:join(root,".f",key),receiptDirectory:join(root,".r",".f",key),owner:componentModuleOwnerV1(posix.dirname(manifest))});
}

async function preparedFactoryV1(work:ComponentModuleWorkV1){
 if(!work.preparedCut)return undefined;
 const groups=await requirePreparedComponentFactoryRostersV1(work.preparedCut,work.invocation,work.control,new Set([work.target.pluginId])),manifest=work.target.cratePath+"/Cargo.toml";
 const found=groups.flatMap(group=>group.shards.filter(row=>row.manifest===manifest&&row.package===work.target.packageName).map(row=>({group,row})));
 if(found.length>1)throw Error("Distinct held factory membership required");return found[0];
}

/** 📸️ Selects browser products only from the actual prepared component cut when present. */
export function componentBrowserProductsRootV1(work:ComponentModuleWorkV1):string{
 const authority=readNativeCallerAuthorityV1(work.invocation.capabilities),mode=authority.original.buildMode;
 if(work.retainedBrowserSource!==undefined){
  if(work.preparedCut!==undefined||work.memory===undefined||mode!=="prototype"||!sameCallerCheckoutV1(authority.original,work.repoRoot))throw Error("Exact retained browser workspace and stage admission required");
  if(work.retainedBrowserModel===undefined)throw Error("Live retained browser model required");
  requireRetainedBrowserAdmissionV1(work.memory,work.invocation,work.retainedBrowserSource,work.retainedBrowserModel,work.control);
  const held=requireRetainedBrowserModelV1(work.retainedBrowserModel,work.invocation,work.control);
  if(held.source!==work.retainedBrowserSource||held.model.component!==work.deliverable.wasm||held.model.intent.pluginId!==work.target.pluginId||held.model.intent.cratePath!==work.target.cratePath)throw Error("Exact retained browser model required");
  const cut=requireRetainedBrowserSourceV1(work.retainedBrowserSource,work.invocation,work.control),plan=requireRetainedBrowserSourcePlanV1(work.retainedBrowserSource,work.invocation,work.control,new Set([work.target.pluginId]));
  if(plan.passes.length!==1||plan.passes[0]?.packages.length!==1||plan.passes[0].packages[0]?.name!==work.target.packageName||plan.passes[0].packages[0]?.manifest!==join(work.repoRoot,work.target.cratePath,"Cargo.toml")||(plan.jobs?.length??0)!==0||Object.values(plan.stageAfter??{}).some(rows=>rows.length))throw Error("Exact retained browser target required");
  return builtPluginModulesRootIn(work.repoRoot,mode,{version:1,sourceDigest:cut.sourceDigest});
 }
 if(work.retainedBrowserModel!==undefined)throw Error("Retained browser source required");
 if(work.preparedCut===undefined)return builtPluginModulesRootIn(work.repoRoot,mode);if(!sameCallerCheckoutV1(authority.original,work.repoRoot))throw Error("Actual browser component workspace required");
 const cut=requirePreparedComponentCutDeclarationV1(work.preparedCut,work.invocation,work.control,join(work.repoRoot,work.target.cratePath,"Cargo.toml"),work.target.packageName);return builtPluginModulesRootIn(work.repoRoot,mode,{version:1,sourceDigest:cut.sourceDigest});
}

/** 🏷️ The jco module name of a component crate. */
function componentBaseV1(target: ComponentSourceOwnerV1): string {
  return target.packageName.replaceAll("-", "_");
}

const identities = new Map<string, Promise<string>>();
/** 🪪️ One tool identity per process: a file's SHA-256 or a command's version answer. */
function toolIdentityV1(key: string, compute: () => Promise<string>): Promise<string> {
  let known = identities.get(key);
  if (!known) { known = compute(); identities.set(key, known); }
  return known;
}

/** 🧬️ The identity of the sources the transpile stage runs: the transpile orchestration, the jco module rewrites and the contract they share. */
async function materializationIdentityV1(): Promise<string> {
  const sources = [
    new URL("../🟦️.ts", import.meta.url),
    new URL("../🧬️jco-module-rewrites/🟦️.ts", import.meta.url),
    new URL("../🧾️contract/🟦️.ts", import.meta.url),
    new URL("../🦀️native-transpile/🟦️.ts", import.meta.url),
  ];
  const digests = await Promise.all(sources.map((source) => fileDigest(fileURLToPath(source))));
  return createHash("sha256").update(digests.join("\n")).digest("hex");
}

/** 🧬️ Keys native transpilation by the stripped component bytes, the content digest of the native executable (which embeds jco and its mode), the materializer
 * sources, the import maps and the module name; no checkout path, vendor tree or build profile enters the key because the closure reads none of them. */
export function transpileStageRequestV1(component: string, materialization: string, base: string, native: string, maps: readonly string[] = PLUGIN_COMPONENT_IMPORT_MAPS_V1) {
  return { stage: "transpile", schemaVersion: 3, inputs: { component }, tools: { materialization, base, "native-transpile": native, maps: createHash("sha256").update(maps.join("\n")).digest("hex") } };
}

/** 🪶️ The optimize stage cache request of one extracted core: its digest, the optimizer's version and content digest, and its arguments (never the thread count). */
export function optimizeStageRequestV1(core: string, version: string, args: readonly string[], binary: string) {
  return { stage: "optimize", schemaVersion: 2, inputs: { core }, tools: { "wasm-opt": version, binary, args: args.join(" ") } };
}

/** 🧾️ Keys metadata-only cores by the streaming implementation that produced them. */
export function stripMetadataStageRequestV1(core: string, implementation: string): StageKeyV1 {
  return { stage: "optimize", schemaVersion: 2, inputs: { core }, tools: { "strip-core-metadata": implementation } };
}

/** 🧾️ The restored transpile stage and its exact component identity. */
export type TranspiledComponentV1 = Readonly<{ directory: string; rawSha256: string; rawBytes: number; strippedSha256: string; observation: TranspileObservationV1 }>;

/** 🪶️ The restored optimized cores and the verified stages that produced them. */
export type OptimizedComponentV1 = Readonly<{ directory: string; cores: readonly Readonly<{ core: string; observation: TranspileObservationV1 }>[] }>;

/** 🔎️ Rechecks the stage cache's returned key and restored file rows. */
export async function verifiedStageV1(key: StageKeyV1, result: StageResultV1, directory: string, signal: AbortSignal): Promise<TranspileObservationV1> {
  if (stageKeyDigestV1(key) !== result.digest) throw Error("Stage result names another key");
  const files = artifactFiles(directory);
  if (files.size !== result.files.length) throw Error("Stage result file coverage differs");
  const seen = new Set<string>();
  for (const row of result.files) {
    signal.throwIfAborted();
    const path = files.get(row.path);
    if (!path || seen.has(row.path) || lstatSync(path).size !== row.bytes || await fileDigest(path, signal) !== row.sha256) throw Error("Stage result file differs");
    seen.add(row.path);
  }
  return { key, digest: result.digest, files: result.files.map(row => ({ ...row })) };
}

/** 🪣️ Runs `body` while the stage holds the memory it is admitted for, when the run has a memory ledger: the stages of a run never all start at once. */
function heldStageV1<T>(work: ComponentModuleWorkV1, stage: string, inputBytes: number, body: () => Promise<T>): Promise<T> {
  return work.memory ? work.memory.hold({ component: work.target.packageName, stage, inputBytes }, work.control.signal, body) : body();
}

/** 🧬️ Transpiles the debug-stripped component through the staged native executable and caches the location-independent module files. */
export async function transpileComponentModulesV1(work: ComponentModuleWorkV1): Promise<TranspiledComponentV1> {
  checkResourceLeaseControl(work.control);if(work.retainedBrowserSource!==undefined||work.retainedBrowserModel!==undefined)componentBrowserProductsRootV1(work);
  const base = componentBaseV1(work.target), output = join(work.work, "transpiled");
  const nativeBinary = nativeTranspileBinaryV1(work.repoRoot, work.deliverable.profile, work.environment);
  const linked = readFileSync(work.deliverable.wasm), cores = componentCoreExtentsV1(linked);
  console.log(`[component] ${work.target.pluginId} linked cores: ${cores.map(core => `${core.bytes} bytes, ${core.functions} functions`).join("; ")}`);
  requireComponentCoreBoundsV1(cores, COMPONENT_PROFILE_POLICIES[work.deliverable.profile].shipped && (work.environment?.SEMIO_WASM_OPT ?? process.env.SEMIO_WASM_OPT) !== "0" ? MAXIMUM_OPTIMIZED_CORE_BYTES_V1 : null);
  const { rawBytes, rawSha256, strippedSha256 } = wasmTranspileInputIdentityV1(linked);
  const [materialization, native] = await Promise.all([
    toolIdentityV1("materialization", materializationIdentityV1),
    fileDigest(nativeBinary, work.control.signal),
  ]);
  const key = transpileStageRequestV1(strippedSha256, materialization, base, native);
  const result = await work.cache.run(key, output, (directory) => heldStageV1(work, "transpile", rawBytes, () => transpilePluginComponentModulesAsync(work.deliverable.wasm, directory, base, { repoRoot: work.repoRoot, mode: work.deliverable.profile, preview2VendorDir: join(componentBrowserProductsRootV1(work), PREVIEW2_VENDOR_RELATIVE), environment: work.environment, control: work.control })), work.control.signal, base, transpileStageRemoteV1(work, nativeBinary, native));
  const observation = await verifiedStageV1(key, result, output, work.control.signal);
  if (await fileDigest(work.deliverable.wasm, work.control.signal) !== rawSha256) throw Error("Component changed during transpilation");
  checkResourceLeaseControl(work.control);
  return { directory: output, rawSha256, rawBytes, strippedSha256, observation };
}

const SHA256_V1 = /^[0-9a-f]{64}$/u;

/** 🧮️ Carries the local stage admission forecast to the remote worker. */
export function remoteStagePeakMegabytesV1(work: ComponentModuleWorkV1, stage: string, inputBytes: number): number {
  const request = { component: work.target.packageName, stage, inputBytes };
  return Math.ceil((work.memory?.predict(request) ?? stageMemoryBytesV1(stage, inputBytes)) / 1048576);
}

/** 🔌️ The command offload of this checkout, `undefined` when offloading is switched off (`SEMIO_OFFLOAD=never`) so the stage runs here.
 * @see ../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts */
async function stageOffloadV1(work: ComponentModuleWorkV1) {
  const environment = work.environment ?? process.env, offload = await import("../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts");
  return offload.offloadModeV1(environment) === "never" ? undefined : { offload, environment, root: environment.SEMIO_UNIT_CACHE_ROOT ?? join(work.cache.root, ".offload") };
}

/** 🛟️ Runs one remote producer so that it never fails a stage: a fault, a refusal or a local answer empties the stage directory and answers `false` (the stage runs here). */
async function remoteStageV1(directory: string, body: () => Promise<boolean>): Promise<boolean> {
  const emptied = (): void => { for (const entry of readdirSync(directory)) rmSync(join(directory, entry), { recursive: true, force: true }); };
  try { if (await body()) return true; } catch {}
  try { emptied(); } catch {}
  return false;
}

/** ☁️ The remote producer of one optimize stage: on a fleet miss, `wasm-opt` over the extracted core runs on an idle machine of the fleet through the command offload (the tool pinned by the content digest of its binary, the core as the only input, `core.wasm` as the only output; the arguments are the shipped ones, never the thread count) and the optimized bytes land in the stage directory exactly as a local run writes them. It answers `false` (the stage runs here) when offloading is switched off (`SEMIO_OFFLOAD=never`), the binary digest is no SHA-256, or the fleet cannot take it.
 * @see ../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts */
export function optimizeStageRemoteV1(work: ComponentModuleWorkV1, core: string, binary: string, args: readonly string[]): StageRemoteV1 {
  return async (directory, signal) => remoteStageV1(directory, async () => {
    const port = await stageOffloadV1(work);
    if (port === undefined || !SHA256_V1.test(binary)) return false;
    const outcome = await port.offload.offloadCommandV1({ tool: { name: "wasm-opt", digest: binary }, arguments: ["@root/in/core.wasm", ...args, "-o", "@root/out/core.wasm"], inputs: new Map([["in/core.wasm", core]]), outputs: new Map([["out/core.wasm", join(directory, "core.wasm")]]), peakMegabytes: remoteStagePeakMegabytesV1(work, "optimize", lstatSync(core).size), root: port.root, environment: port.environment, label: `wasm-opt ${componentBaseV1(work.target)}/${basename(core)}`, key: null, signal });
    return outcome.kind === "done";
  });
}

/** ☁️ The remote producer of one transpile stage: the native executable is shipped as an input pinned by the digest in the key (the worker checks it after placing the inputs), the debug-stripped component is the only other input and every file the executable writes below `out/transpiled` lands in the stage directory; then the same two module rewrites a local run applies are applied here, so the stage holds exactly the files a local run leaves. It answers `false` (the stage runs here) when offloading is switched off, the digest is no SHA-256 or the fleet cannot take it.
 * @see ../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts */
export function transpileStageRemoteV1(work: ComponentModuleWorkV1, binary: string, native: string): StageRemoteV1 {
  return async (directory, signal) => remoteStageV1(directory, async () => {
    const port = await stageOffloadV1(work), base = componentBaseV1(work.target);
    if (port === undefined || !SHA256_V1.test(native)) return false;
    mkdirSync(work.work, { recursive: true });
    const input = `in/${base}.nodebug.wasm`;
    const outcome = await withDebugStrippedTranspileInputV1(work.deliverable.wasm, work.work, component =>
      port.offload.offloadCommandV1({ tool: { name: "native-transpile", digest: native, file: binary }, arguments: nativeTranspileArgsV1(`@root/${input}`, "@root/out/transpiled", base, PLUGIN_COMPONENT_IMPORT_MAPS_V1), inputs: new Map([[input, component]]), outputs: new Map(), directories: new Map([["out/transpiled", directory]]), peakMegabytes: remoteStagePeakMegabytesV1(work, "transpile", lstatSync(work.deliverable.wasm).size), root: port.root, environment: port.environment, label: `transpile ${base}`, key: null, signal }));
    if (outcome.kind !== "done") return false;
    rewriteJcoAsyncResultLiftingAt(join(directory, `${base}.js`));
    rewriteJcoComponentFactoryAt(join(directory, `${base}.js`));
    return true;
  });
}

/** 🪶️ Optimizes shipped cores with Binaryen and verifies inputs and outputs. A core beyond the declared optimizer bound fails the build; `SEMIO_WASM_OPT=0` ships the transpiled cores as they are. */
export async function optimizeComponentCoresV1(work: ComponentModuleWorkV1, transpiled: TranspiledComponentV1, cores?: number): Promise<OptimizedComponentV1 | null> {
  if(work.retainedBrowserSource!==undefined||work.retainedBrowserModel!==undefined)componentBrowserProductsRootV1(work);
  checkResourceLeaseControl(work.control);
  if (!COMPONENT_PROFILE_POLICIES[work.deliverable.profile].shipped || (work.environment?.SEMIO_WASM_OPT ?? process.env.SEMIO_WASM_OPT) === "0") return null;
  const output = join(work.work, "optimized"), signal = work.control.signal;
  mkdirSync(output, { recursive: true });
  const observations: { core: string; observation: TranspileObservationV1 }[] = [];
  for (const file of pluginCoreModuleFilesV1(transpiled.directory, componentBaseV1(work.target))) {
    const core = join(transpiled.directory, file), stage = join(work.work, `optimize-${file}`), input = await fileDigest(core, work.control.signal), source = transpiled.observation.files.find(row => row.path === file);
    if (!source || source.sha256 !== input || lstatSync(core).size !== source.bytes) throw Error("Transpiled core changed before optimization");
    const label = `${componentBaseV1(work.target)}/${file}`;
    const { command, args } = pluginWasmOptToolV1({ repoRoot: work.repoRoot }, pluginCoreExtentV1(core), componentBaseV1(work.target));
    const [version, binary] = await Promise.all([
      toolIdentityV1(`wasm-opt:${command}`, () => captureOwnedCommandV1(command, ["--version"], work.repoRoot, { control: work.control }).then(text => text.trim())),
      toolIdentityV1(`wasm-opt-binary:${command}`, () => fileDigest(command, signal)),
    ]);
    const key = optimizeStageRequestV1(input, version, args, binary);
    const result = await work.cache.run(key, stage, directory => heldStageV1(work, "optimize", source.bytes, () => optimizePluginCoreModuleAsync(core, join(directory, "core.wasm"), { repoRoot: work.repoRoot, preview2VendorDir: "", environment: work.environment, ...(cores === undefined ? {} : { cores }), control: work.control })), signal, label, optimizeStageRemoteV1(work, core, binary, args));
    const observation = await verifiedStageV1(key, result, stage, work.control.signal);
    if (await fileDigest(core, work.control.signal) !== input) throw Error("Transpiled core changed during optimization");
    observations.push({ core: file, observation });
    renameSync(join(stage, "core.wasm"), join(output, file));
    rmSync(stage, { recursive: true, force: true });
  }
  checkResourceLeaseControl(work.control);
  return { directory: output, cores: observations };
}

/** 🧩️ Assembles the module next to its final directory (so relative imports resolve exactly as published): the transpiled files with the optimized cores
 * swapped in, the host shim, and the preview2 shim imports pointed at the plugin-modules vendor directory. */
async function assembleComponentModuleV1(work:ComponentModuleWorkV1,transpiled:string,optimized:string|null,temporary:string,vendor:string,maximumFiles:number,maximumBytes:number):Promise<string>{
 checkResourceLeaseControl(work.control);if(work.target.directoryName===undefined&&!await preparedFactoryV1(work))throw Error("Authored deployment directory or held factory required");mkdirSync(temporary,{recursive:true});const shim=hostShimSource();let bytes=Buffer.byteLength(shim);if(bytes>maximumBytes)throw Error("Finite browser shim extent required");for(const[name,path]of artifactFiles(transpiled,maximumFiles-1,maximumBytes-bytes)){const source=optimized&&existsSync(join(optimized,name))?join(optimized,name):path,destination=join(temporary,name),facts=lstatSync(source),extent=facts.size;if(!facts.isFile()||facts.isSymbolicLink()||facts.nlink!==1||destination.length>publicationSchema.definitions.Protocol.const.maximumPathUnits||extent>maximumBytes-bytes)throw Error("Finite assembled browser extent required");bytes+=extent;mkdirSync(dirname(destination),{recursive:true});await withArtifactDescriptorSlotV1(()=>withArtifactDescriptorSlotV1(()=>copyFile(source,destination)));}writeFileSync(join(temporary,PLUGIN_HOST_SHIM_FILE),shim);rewritePreview2ShimImports(join(temporary,`${componentBaseV1(work.target)}.js`),vendor);checkResourceLeaseControl(work.control);return temporary;
}

/** 🔎️ The probe stage: the assembled module's own `describe()` under JSPI, cached by the digest of every module file and the node version. */
/** 🧪️ The probe stage cache request: the probe source is part of the key, so a changed probe can never reuse the semantic bytes of an older one. */
export function probeStageRequestV1(inputs: Record<string, string>, node: string, source: string = PLUGIN_DESCRIPTOR_PROBE_SOURCE) {
  return { stage: "probe", schemaVersion: 2, inputs, tools: { node, probe: createHash("sha256").update(source).digest("hex") } };
}

/** 🪄️ The two files a remote probe runs from `in/`: the unchanged probe source and a fixed entry that points `process.argv[1]` at the module and writes what the probe prints to the declared output file (a command declares output files, never a stream). */
const PROBE_ENTRY_SOURCE_V1 = `import { writeFileSync } from "node:fs";
const [, , out, module] = process.argv;
process.argv.splice(1, 2, module);
process.stdout.write = (chunk) => { writeFileSync(out, chunk); return true; };
await import("./probe.mjs");
`;

/** ☁️ The remote producer of one probe stage: the module's `describe()` runs under the `node` of the fleet that has exactly this machine's `node` file (the worker offers it by digest; nothing is shipped), over the module files and the preview2 vendor files placed at the relative layout the module's imports expect; the base64 answer is decoded into `semantic.bin` as a local run does. It answers `false` (the stage runs here) when offloading is switched off, the layout does not fit below the input root or the fleet cannot take it.
 * @see ../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts */
export function probeStageRemoteV1(work: ComponentModuleWorkV1, module: string, vendor: string, source: string = PLUGIN_DESCRIPTOR_PROBE_SOURCE): StageRemoteV1 {
  return async (directory, signal) => remoteStageV1(directory, async () => {
    const port = await stageOffloadV1(work), base = componentBaseV1(work.target);
    if (port === undefined) return false;
    const { commandToolDigestV1, defaultCommandToolFindersV1 } = await import("../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧰️command/🛠️worker-tools/🟦️.ts"), path = await defaultCommandToolFindersV1(work.repoRoot, port.environment).node?.();
    if (path === undefined) return false;
    const node = await toolIdentityV1(`node-binary:${path}`, async () => commandToolDigestV1(path));
    const vendorAt = posix.normalize(posix.join("in/m", relative(module, vendor).split(sep).join("/")));
    if (!SHA256_V1.test(node) || !vendorAt.startsWith("in/")) return false;
    const inputs = new Map<string, string>();
    for (const [name, file] of artifactFiles(module)) inputs.set(`in/m/${name}`, file);
    for (const [name, file] of artifactFiles(vendor)) if (inputs.has(`${vendorAt}/${name}`)) return false; else inputs.set(`${vendorAt}/${name}`, file);
    mkdirSync(work.work, { recursive: true });
    const scratch = mkdtempSync(join(work.work, ".probe-remote-")), answer = join(scratch, "semantic.b64");
    try {
      writeFileSync(join(scratch, "probe.mjs"), source);
      writeFileSync(join(scratch, "run.mjs"), PROBE_ENTRY_SOURCE_V1);
      inputs.set("in/probe.mjs", join(scratch, "probe.mjs")).set("in/run.mjs", join(scratch, "run.mjs"));
      const outcome = await port.offload.offloadCommandV1({ tool: { name: "node", digest: node }, arguments: ["--experimental-wasm-jspi", "@root/in/run.mjs", "@root/out/semantic.b64", `@root/in/m/${base}.js`], inputs, outputs: new Map([["out/semantic.b64", answer]]), root: port.root, environment: port.environment, label: `probe ${base}`, key: null, signal });
      if (outcome.kind !== "done") return false;
      const text = readFileSync(answer, "utf8").trim();
      if (!/^[A-Za-z0-9+/]+={0,2}$/u.test(text)) return false;
      writeFileSync(join(directory, "semantic.bin"), Buffer.from(text, "base64"));
      return true;
    } finally { rmSync(scratch, { recursive: true, force: true }); }
  });
}

async function probeComponentModuleV1(work: ComponentModuleWorkV1, module: string,vendor:string,receipt:TranspileReceiptV1): Promise<Uint8Array> {
  checkResourceLeaseControl(work.control);
  const inputs: Record<string, string> = {};
  const cores: StageFileV1[] = [], base = componentBaseV1(work.target);
  for (const [name, path] of artifactFiles(module)) {
    inputs[name] = await fileDigest(path, work.control.signal);
    if (name.startsWith(`${base}.core`) && name.endsWith(".wasm")) cores.push({ path: name, bytes: lstatSync(path).size, sha256: inputs[name]! });
  }
  verifyPublishedCoresV1(receipt, cores);
  for (const [name, path] of artifactFiles(vendor)) inputs[`vendor/${name}`] = await fileDigest(path, work.control.signal);
  const node = await toolIdentityV1("node", () => captureOwnedCommandV1("node", ["--version"], work.repoRoot, { control: work.control }).then((text) => text.trim())), output = join(work.work, "probe");
  await work.cache.run(probeStageRequestV1(inputs, node), output, (directory) => heldStageV1(work, "browser", cores.reduce((sum, core) => sum + core.bytes, 0), async () => { writeFileSync(join(directory, "semantic.bin"), await probeModuleDescriptor(join(module, `${componentBaseV1(work.target)}.js`), work.repoRoot, work.control, work.environment)); }), work.control.signal, componentBaseV1(work.target), probeStageRemoteV1(work, module, vendor));
  checkResourceLeaseControl(work.control);
  return readArtifactBytesV1(join(output,"semantic.bin"),CATALOG_DESCRIPTOR_MAX_BYTES,work.control.signal);
}

/** 📦️ Publishes the assembled module: its semantic descriptor, the bridge, a copy of the receipt that binds the two and the source list the receipt's
 * source tree digest names, staged atomically under the component's one ownership key. The module's `describe()` must hash to the receipt's semantic
 * descriptor and the sources to its source tree digest, so activation can refuse the module once its sources move on.
 * @see ../../../🖨️describe/🏷️component-receipt/🌳️sources/🧬️schema/🔣️.json */
async function publishComponentModuleV1(work: ComponentModuleWorkV1, module: string, semantic: Uint8Array, receipt: ComponentReceiptV1,sources:ComponentSourcesV1,transpileReceipt:TranspileReceiptV1,maximumFiles:number,maximumBytes:number,onModulePublished?:ArtifactPublicationOptions["onPublished"]): Promise<string> {
  checkResourceLeaseControl(work.control);
  const mode=readNativeCallerAuthorityV1(work.invocation.capabilities).original.buildMode,root=componentBrowserProductsRootV1(work),factory=await preparedFactoryV1(work),layout=factory?factoryBrowserLayoutV1(root,factory.row.manifest):undefined,base=componentBaseV1(work.target);if(!layout&&work.target.directoryName===undefined)throw Error("Actual browser destination required");const output=layout?.directory??join(root,work.target.directoryName!);
  if(receipt.profile!==mode)throw Error("Component receipt must match its actual Original mode");
    if (createHash("sha256").update(semantic).digest("hex") !== receipt.semanticDescriptorSha256) throw new Error(`${work.target.pluginId}: the module's describe() is not the semantic descriptor its receipt names`);
    if (sources.sourceTreeDigest !== receipt.sourceTreeDigest) throw new Error(`${work.target.pluginId}: the published sources are not the sources its receipt names`);
    const descriptor=finalizePluginDescriptor(semantic,work.target.pluginId),parsed=JSON.parse(descriptor.json);if(factory&&(!isDeepStrictEqual(parsed.components,[{id:factory.row.component,apps:factory.row.apps}])||!isDeepStrictEqual(parsed.manifest?.apps?.map((app:{id:string})=>app.id),factory.row.apps)))throw Error("Browser descriptor must cover exactly its held factory apps");const payload=new Map<string,Uint8Array|string>([["🛂️.descriptor.semio",descriptor.pack],["🔣️.json",descriptor.json],[COMPONENT_RECEIPT_FILE,encodeComponentReceiptV1(receipt)],[COMPONENT_SOURCES_FILE,encodeComponentSourcesV1(sources)],["🧾️transpile.json",JSON.stringify(admitTranspileReceiptV1(transpileReceipt))+"\n"]]);if(!factory)payload.set(MODULE_BRIDGE_FILE,pluginComponentBridgeSource(base,monolithicComponentTable(parsed,base)));const existing=artifactFiles(module,maximumFiles,maximumBytes);if(factory&&existing.has(MODULE_BRIDGE_FILE))throw Error("Factory intermediate cannot contain a final bridge");let bytes=0,count=existing.size;
    for(const[name,path]of existing)if(!payload.has(name))bytes+=lstatSync(path).size;for(const[name,value]of payload){if(!existing.has(name))count++;bytes+=typeof value==="string"?Buffer.byteLength(value):value.byteLength;}if(count>maximumFiles||bytes>maximumBytes)throw Error("Final browser module exceeds combined scratch grant");for(const[name,value]of payload)writeFileSync(join(module,name),value);
    const finalCores: StageFileV1[] = [];
    for (const [name, path] of artifactFiles(module)) if (name.startsWith(`${base}.core`) && name.endsWith(".wasm")) finalCores.push({ path: name, bytes: lstatSync(path).size, sha256: await fileDigest(path, work.control.signal) });
    verifyPublishedCoresV1(transpileReceipt, finalCores);
    work.control.signal.throwIfAborted();
    const files=artifactFiles(module);
    componentBrowserProductsRootV1(work);
    const owner = componentModuleOwnerV1(work.target.cratePath);
    const cut = work.preparedCut === undefined ? undefined : requirePreparedComponentCutV1(work.preparedCut, work.invocation, work.control);
    const identity = {
      owner,
      plugin: work.target.pluginId,
      package: work.target.packageName,
      profile: receipt.profile,
      sourceTreeDigest: receipt.sourceTreeDigest,
      provenanceSha256: receipt.provenanceSha256,
      sourceCutDigest: cut?.sourceDigest ?? null,
    };
    const browserReceipt = await captureBrowserReceiptV1(files, identity, work.control.signal);
    await withRepositoryCacheStoreV1(work.repoRoot, "products", work.invocation, work.control, async (store, storePhase) => {
      await withRepositoryArtifactDestinationV1({
        workspace: work.repoRoot, invocation: work.invocation, storage: store.storage,
        control: store.control, phaseControl: storePhase, directory: output,
      }, destination => stageRepositoryArtifacts(destination, owner, files, {onPublished:onModulePublished}));
      await withRepositoryArtifactGroupV1({
        workspace: work.repoRoot, invocation: work.invocation, storage: store.storage,
        control: store.control, phaseControl: storePhase, retainFileDigests: true,
        requests: [{ version: 1, path: output, owner, maximumBytes, maximumFiles }],
      }, reader => withRepositoryArtifactGroupTaskV1(reader, work.invocation, async held => {
        const artifact = held.artifacts[0]!;
        if (!verifyInspectedBrowserReceiptV1(artifact.files, artifact.fileDigests, artifact.fileBytes, browserReceipt, identity, artifact.control.signal)) {
          throw Error("Published browser artifact differs from its receipt");
        }
        await artifact.recheck();
        if (work.preparedCut !== undefined) requirePreparedComponentCutV1(work.preparedCut, work.invocation, artifact.control);
        if(factory&&!isDeepStrictEqual(await preparedFactoryV1({...work,control:artifact.control}),factory))throw Error("Held factory changed during browser publication");
        const receiptFile = join(dirname(module), "browser-receipt.json");
        writeFileSync(receiptFile, JSON.stringify(browserReceipt) + "\n");
        const receiptDirectory = layout?.receiptDirectory??join(componentBrowserProductsRootV1(work), ".r", work.target.directoryName!);
        await withRepositoryArtifactDestinationV1({
          workspace: work.repoRoot, invocation: work.invocation, storage: store.storage,
          control: store.control, phaseControl: artifact.control, directory: receiptDirectory,
        }, destination => stageRepositoryArtifacts(destination, "browser-receipt:" + work.target.cratePath, new Map([["receipt.json", receiptFile]])));
        await artifact.recheck();
      }));
    });
    return output;
}

/** 🌐️ Retains one genuine vendor reader and funded assembled module through actual probe and final publication. */
export async function publishComponentBrowserV1(work:ComponentModuleWorkV1,transpiled:TranspiledComponentV1,optimized:OptimizedComponentV1|null,receipt:ComponentReceiptV1,sources:ComponentSourcesV1,withCompilerFiles:<T>(phase:CompilerAdmissionControl,body:(writer:CompilerAdmissionControl)=>Promise<T>)=>Promise<T>,onModulePublished?:ArtifactPublicationOptions["onPublished"]):Promise<void>{
 const mode=readNativeCallerAuthorityV1(work.invocation.capabilities).original.buildMode,policy=publicationSchema.definitions.Protocol.const;if(receipt.profile!==mode)throw Error("Exact actual browser publication mode required");
 if(work.preparedCut!==undefined||work.retainedBrowserSource!==undefined){const cut=work.retainedBrowserSource!==undefined?requireRetainedBrowserSourceV1(work.retainedBrowserSource,work.invocation,work.control):requirePreparedComponentCutV1(work.preparedCut!,work.invocation,work.control);componentBrowserProductsRootV1(work);if(work.retainedBrowserSource!==undefined){const held=requireRetainedBrowserModelV1(work.retainedBrowserModel!,work.invocation,work.control);if(receipt!==held.model.receipt||sources!==held.sources)throw Error("Held browser model evidence required");}if(receipt.sourceTreeDigest!==sources.sourceTreeDigest)throw Error("Browser receipt provenance mismatch");await assertComponentCheckoutProvenanceV1(cut.sourceRoot,{sourceTreeDigest:sources.sourceTreeDigest,sources:sources.rows},work.control.signal);}
 await withRepositoryCacheStoreV1(work.repoRoot,"products",work.invocation,work.control,(store,storePhase)=>withRepositoryArtifactV1({workspace:work.repoRoot,invocation:work.invocation,storage:store.storage,control:store.control,phaseControl:storePhase,request:{version:1,path:join(componentBrowserProductsRootV1(work),PREVIEW2_VENDOR_RELATIVE),owner:"browser-support:preview2",maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles}},reader=>withRepositoryArtifactTaskV1(reader,work.invocation,async artifact=>{
  await withArtifactScratchV1({workspace:work.repoRoot,invocation:work.invocation,storage:store.storage,control:store.control,phaseControl:artifact.control,request:{version:1,mode,owner:"browser/module/"+work.target.pluginId}},scratch=>withArtifactDestinationTaskV1(scratch,work.invocation,async sink=>{
   let total=0;const vendor=join(sink.directory,PREVIEW2_VENDOR_RELATIVE);for(const name of artifact.files){const source=join(artifact.path,name),destination=join(vendor,name),size=lstatSync(source).size;if(destination.length>policy.maximumPathUnits||size>policy.maximumOutputBytes-total)throw Error("Browser vendor scratch extent exceeded");total+=size;mkdirSync(dirname(destination),{recursive:true});await withArtifactDescriptorSlotV1(()=>withArtifactDescriptorSlotV1(()=>copyFile(source,destination)));}
   const maximumFiles=policy.maximumFiles-artifact.files.length,maximumBytes=policy.maximumOutputBytes-total;
   const {module,semantic,transpileReceipt}=await withCompilerFiles(sink.control,async writer=>{
    const compilerWork={...work,control:writer};
    if (receipt.wasmSha256 !== transpiled.rawSha256 || receipt.wasmBytes !== transpiled.rawBytes || await fileDigest(work.deliverable.wasm, writer.signal) !== transpiled.rawSha256) throw Error("Component receipt does not bind the transpile input");
    const transpileReceipt = admitTranspileReceiptV1({ version: 1, profile: receipt.profile, optimization: optimized ? "applied" : "omitted", componentReceiptSha256: createHash("sha256").update(encodeComponentReceiptV1(receipt)).digest("hex"), rawComponentSha256: transpiled.rawSha256, strippedComponentSha256: transpiled.strippedSha256, transpile: transpiled.observation, optimized: optimized?.cores ?? [] });
    const module=await assembleComponentModuleV1(compilerWork,transpiled.directory,optimized?.directory ?? null,join(sink.directory,"module"),vendor,maximumFiles,maximumBytes);
    artifactFiles(sink.directory);
    return {module,transpileReceipt,semantic:await probeComponentModuleV1(compilerWork,module,vendor,transpileReceipt)};
   });
   await artifact.recheck();
   await publishComponentModuleV1({...work,control:sink.control},module,semantic,receipt,sources,transpileReceipt,maximumFiles,maximumBytes,onModulePublished);
  }));
 })));
}
