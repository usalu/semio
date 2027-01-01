import {ensureInfiniteFontPublicationV1} from "../../../../../../💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts";
import { lstatSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { holdOwnedRunSourceV1, ownedSourceSnapshotEnvironmentV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import { componentsWithNewerSourcesV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { BundleScript, createIssuedResourceControlV1, createRequestedIssuedResourceControlV1, readIssuedScriptProcessEnvelopeV1, withContainedScriptInvocationV1, withScriptInvocationCapacityReadyV1, type ScriptCommand, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { advanceScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { requireOwnedPlaygroundSourceCutControlV1, requireReceivedPlaygroundCutControlV1, requireReceivedPlaygroundExecutionRootV1, type PlaygroundSourceCutV1 } from "../📸️cut/🟦️.ts";
import { readOwnedBuildInvocationV1 } from "../../../🏗️build/📥️caller/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../🏃️process/🔌️providers/🟦️.ts";
import { DESCRIPTOR_EMITTER_MANIFEST_V1, descriptorEmitterBinaryNameV1, descriptorEmitterPinArgumentsV1, descriptorEmitterRequestV1, type DescriptorEmitterPinV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { GENERATED_PLAYGROUNDS_PROJECTION, GENERATED_PLUGINS_PROJECTION, runtimeCatalogBuildInventoryV1, readGeneratedCatalogProjection, runtimeCatalogProjectionRootV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, builtPluginModulesRootIn, developmentRuntimeRoot, playgroundSessionsRootV1, preparedComponentVerdict, readActivationReceipt, type PreparedComponentFacts } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { frameworkOsEngineBindingsV1, frameworkOsEngineDeliveriesV1, frameworkOsEngineFacetV1, frameworkOsEngineSourceOwnersV1 } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { engineWasmProducerScriptV1, missingEngineBindingsV1, missingFilesV1, undeclaredEngineProducerV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🟦️.ts";
import { loadDevContribution } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { retryHostActivationV1, retryRequiredActivationV1, requireBootVerdictsV1, requiredBootDecisionV1, serveExistingHostActivationErrorV1 } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts";
import { playgroundCatalog, resolvePlaygroundFilter } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🏗️build/📋️plan/🟦️.ts";
import { MODULE_SHARD_DIRECTORY, moduleDirectoryName } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { SHARD_WORKER_FILE } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { shardWorkerPublicationV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts";
import { fontAssetPublicationRootV1 } from "../../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/📦️publication/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { nativePlaygroundRunArgumentsV1, rootDevPlaygroundRequestV1, type PlaygroundServeRequestV1 } from "../🌱️birth/📨️playground-request/🟦️.ts";
import { playgroundPhysicalKindV1, selectPlaygroundCatalogProviderV1 } from "./🗂️catalog/🏭️provider/🟦️.ts";
import { runPlaygroundStageV1 } from "./🧱️stages/🟦️.ts";
import {runSnapshotStepV1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts";
import {describeWorkspaceComponentsV1,readmitPlaygroundClosureV1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🩹️readmission/🟦️.ts";
import { selectRendererDeliveriesV1, runRendererDeliveryStagesV1, produceRendererDeliveryV1 } from "./🧱️stages/🕸️renderer/🟦️.ts";
import { browserWasmToolingRequiredV1, prepareBrowserWasmToolingV1 } from "./🕸️tooling/🟦️.ts";
import { playgroundActivationRequiredV1, playgroundComponentPassesV1, runPlaygroundComponentPassesV1 } from "./🧮️passes/🟦️.ts";
import { nativeHostFilesystemViewV1, nativeHostTaskV1, playgroundNativeHostArtifactV1 } from "../../../🎮️playground/🖥️native-host/🟦️.ts";
import { createNativeHostSourceEditReceiverV1 } from "../../../🎮️playground/🖥️native-host/🔁️churn/🟦️.ts";
import { issueStoreReceiptV1, settleStoreReceiptV1 } from "../../../🏗️build/🧾️store-receipt/🟨️.mjs";
import { judgeNativeServeExistingPairV1, planNativeServeExistingV1, requireNativeServeExistingV1, type NativeServeExistingFactsV1 } from "./🚀️serve-existing/🟦️.ts";
import { HOST_GUEST_CONTRACT_RECORD_FILE, encodeHostGuestContractIdentityV1, hostGuestContractIdentityV1, readHostGuestContractIdentityV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import { nativeCallerPhaseV1, readNativeCallerAuthorityV1, type NativeOrchestrationCallerV1 } from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { runSourceEnvironmentV1, type RunSourceV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";

function publicationMissing(root: string, files: readonly string[]): boolean {
  const kinds = files.map(file => playgroundPhysicalKindV1(join(root, file)));
  if (kinds.some(kind => kind !== null && kind !== "file")) throw refuseDevV1("invalid","playground.expected-a-physical-playground-publication-file");
  return kinds.includes(null);
}

/** 🗂️ Locates the declared publication in an already retained playground source. */
export async function retainedPlaygroundCatalogRootV1(sourceRoot:string):Promise<string>{
 const owner=await selectPlaygroundCatalogProviderV1(sourceRoot,undefined);
 return join(sourceRoot,owner.publication.outputRoot);
}

export { ensurePlaygroundCatalogV1 } from "./🗂️catalog/🔄️refresh/🟦️.ts";

/** 🗓️ Validates the retained playground session against the current catalog projection and stages it again when it is absent or stale; answers whether it was staged. */
export async function ensurePlaygroundSessionV1(workspace: string, invocation: ScriptInvocation, variant: string, profile: "prototype" | "release"): Promise<boolean> {
  const sessionRoot = join(playgroundSessionsRootV1(workspace, profile), variant);
  const { refreshPlaygroundSessionPublicationV1, stagePlaygroundSession } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts");
  const projection = readGeneratedCatalogProjection();
  if (!projection.playgrounds.some(row => row.variant === variant)) throw refuseDevV1("failed","playground.selected-playground-requires-current-compiled-descriptor",{variant:String(variant)});
  return refreshPlaygroundSessionPublicationV1(projection, async () => {
    await advanceScriptInvocation(invocation, "playground:session-validation", "loading");
    if (publicationMissing(sessionRoot, [".semio-artifact.json"])) return undefined;
    const { retainedPlaygroundSessionProjectionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
    return retainedPlaygroundSessionProjectionV1(workspace, invocation, variant);
  }, async current => {
    await advanceScriptInvocation(invocation, "playground:session-staging", "running");
    const { session } = await stagePlaygroundSession(workspace, invocation, variant, current);
    sayDevV1("playground.playground-session-plugins-staged",{variant:String(variant),count:session.plugins.length});
  });
}

/** 🌐️ Publishes the browser support files (preview2 vendor, shard worker, infinite fonts) when missing. */
export async function ensureBrowserSupport(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release"): Promise<void> {
  const moduleRoot = builtPluginModulesRootIn(workspace, mode);
  if (publicationMissing(moduleRoot, [join(PREVIEW2_VENDOR_RELATIVE, ".semio-artifact.json"), join(MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE)]) || shardWorkerPublicationV1(readFileSync(join(moduleRoot, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), "utf8")) !== "current") {
    const { SupportScript } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts");
    const support = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript");
    await new SupportScript(support, workspace, invocation).run([]);
  }
  await ensureInfiniteFontPublicationV1(workspace, invocation, mode);
}

/** 🗂️ Resolves renderer deliveries from the selected playground contribution. */
function rendererEngineDeliveriesV1(workspace:string,variant:string,mode:"prototype"|"release") {
  const contribution=loadDevContribution(workspace,resolvePlaygroundFilter(variant));
  const facet=frameworkOsEngineFacetV1(contribution?.browserSessionFactories??[]);
  return frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(workspace,"products"),{version:1,mode,facet});
}

/** 🔎️ Tests the declared renderer delivery without accepting it as a validated product. */
function rendererEngineMissingV1(delivery:ReturnType<typeof rendererEngineDeliveriesV1>[number]):boolean {return publicationMissing(delivery.root,[".semio-artifact.json",...delivery.files]);}

/** 🕸️ Rechecks and publishes one selected renderer after its stage is admitted. */
export async function ensureRendererEngine(workspace:string,invocation:ScriptInvocation,variant:string,mode:"prototype"|"release",deferPuzzle:boolean,engine:string):Promise<void> {
  await produceRendererDeliveryV1(rendererEngineDeliveriesV1(workspace,variant,mode),engine,deferPuzzle,rendererEngineMissingV1,async delivery=>{
    const owner=join(workspace,delivery.sourceOwner);
    const {WasmScript}:{WasmScript?:unknown}=await import(pathToFileURL(join(owner,"📜️script.ts")).href);
    if(typeof WasmScript!=="function"||!(WasmScript.prototype instanceof BundleScript))throw refuseDevV1("failed","playground.declared-browser-engine-requires-an-owned-wasm",{packageName:String(delivery.packageName)});
    const Producer=WasmScript as ScriptCommand;
    await new Producer(owner,workspace,invocation).run([]);
  });
}

/** 🧰️ Publishes the explicitly requested browser engine deliveries and their fonts. */
export async function publishBrowserToolsV1(workspace:string,invocation:ScriptInvocation,mode:"prototype"|"release",engines:readonly string[]):Promise<void> {
  const deliveries=frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(workspace,"products"),{version:1,mode,facet:"distribution"});
  for(const id of engines)if(!deliveries.some(delivery=>delivery.id===id))throw Error(`Invalid renderer engine delivery: ${id}`);
  const missing=deliveries.filter(delivery=>engines.includes(delivery.id)&&rendererEngineMissingV1(delivery));
  if(missing.length){
    const {NativeDependenciesScript}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts");
    const control=scriptCompilerAdmissionControlV1(invocation,"playground:browser-wasm-tooling",0);
    await prepareBrowserWasmToolingV1(browserWasmToolingRequiredV1(0,missing.map(delivery=>delivery.id)),()=>new NativeDependenciesScript(workspace,workspace,invocation).runWithControl(["browser-wasm"],control),async()=>{
      const [{withRepositoryToolingStoreV1},{prepareBinaryen}]=await Promise.all([import("../../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts"),import("../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts")]);
      await withRepositoryToolingStoreV1(workspace,invocation,control,async store=>{await prepareBinaryen(workspace,store);});
    });
    for(const delivery of missing)await produceRendererDeliveryV1(deliveries,delivery.id,false,rendererEngineMissingV1,async row=>{
      const owner=join(workspace,row.sourceOwner);
      const {WasmScript}:{WasmScript?:unknown}=await import(pathToFileURL(join(owner,"📜️script.ts")).href);
      if(typeof WasmScript!=="function"||!(WasmScript.prototype instanceof BundleScript))throw refuseDevV1("failed","playground.declared-browser-engine-requires-an-owned-wasm",{packageName:String(row.packageName)});
      const Producer=WasmScript as ScriptCommand;
      await new Producer(owner,workspace,invocation).run([]);
    });
  }
  await ensureInfiniteFontPublicationV1(workspace,invocation,mode);
}

/** 🧰️ Prepares the pinned browser toolchain only for missing declared engine publications. */
async function preparePlaygroundBrowserWasmV1(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", facet: "renderer" | "play"): Promise<void> {
  const playground = playgroundCatalog().find(row => row.variant === variant);
  if (!playground) throw refuseDevV1("failed", "playground.missing-generated-playground", { variant: String(variant) });
  const missingSources = playground.engines.filter(engine => {
    const binding = frameworkOsEngineBindingsV1(relative(workspace, resolve(workspace, engine)));
    return binding !== undefined && missingFilesV1(join(workspace, binding.directory), binding.files, path => playgroundPhysicalKindV1(path) === "file").length > 0;
  }).length;
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  const missingRenderer = selectRendererDeliveriesV1(frameworkOsEngineDeliveriesV1(products, { version: 1, mode, facet }), false, rendererEngineMissingV1).map(delivery => delivery.id);
  const needed = browserWasmToolingRequiredV1(missingSources, missingRenderer);
  if (!needed) return;
  const { NativeDependenciesScript } = await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts");
  const control = scriptCompilerAdmissionControlV1(invocation, "playground:browser-wasm-tooling", 0);
  await prepareBrowserWasmToolingV1(needed, () => new NativeDependenciesScript(workspace, workspace, invocation).runWithControl(["browser-wasm"], control), async () => {
    const [{ withRepositoryToolingStoreV1 }, { prepareBinaryen }] = await Promise.all([
      import("../../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts"),
      import("../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts"),
    ]);
    await withRepositoryToolingStoreV1(workspace, invocation, control, async store => { await prepareBinaryen(workspace, store); });
  });
}

/** 🕸️ Produces the wasm bindings of every engine the playground row declares beside its sources, through the engine's own `wasm` producer script, and refuses with the engine's `wasm` target named when they stay absent.
 * @see ../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🟦️.ts */
export async function ensurePlaygroundEngines(workspace: string, invocation: ScriptInvocation, variant: string): Promise<void> {
  const playground = playgroundCatalog().find(row => row.variant === variant);
  if (!playground) throw refuseDevV1("failed","playground.missing-generated-playground",{variant:String(variant)});
  for (const engine of playground.engines) {
    const bindings = frameworkOsEngineBindingsV1(relative(workspace, resolve(workspace, engine)));
    if (bindings === undefined) continue;
    const root = bindings.sourceOwner;
    const absent = () => missingFilesV1(join(workspace, bindings.directory), bindings.files, path => playgroundPhysicalKindV1(path) === "file");
    if (absent().length === 0) continue;
    const project = JSON.parse(readFileSync(join(workspace, root, "📋️project.json"), "utf8")) as { name: string };
    const script = engineWasmProducerScriptV1(project, root);
    if (script === undefined) throw undeclaredEngineProducerV1(root);
    const { WasmScript }: { WasmScript?: unknown } = await import(pathToFileURL(join(workspace, script)).href);
    if (typeof WasmScript !== "function" || !(WasmScript.prototype instanceof BundleScript)) throw undeclaredEngineProducerV1(root);
    const Producer = WasmScript as ScriptCommand;
    await new Producer(join(workspace, dirname(script)), workspace, invocation).run([]);
    const left = absent();
    if (left.length > 0) throw missingEngineBindingsV1(bindings.directory, left, `${project.name}:wasm`);
  }
}

/** 🧩️ Selects only the components needed to boot whose browser publication is missing or incomplete. */
export function missingPlaygroundBootComponentsV1(boot: ReadonlySet<string>, factsFor: (pluginId: string) => PreparedComponentFacts): ReadonlySet<string> {
  return new Set([...boot].filter(pluginId => preparedComponentVerdict(factsFor(pluginId)).kind !== "prepared"));
}

/** 🛠️ Checks whether the selected compiler prerequisite is physically published for this host. */
export function playgroundDescriptorEmitterMissingV1(products: string, mode: "prototype" | "release", platform: string, missing = publicationMissing): boolean {
  const intent = { version: 1, mode, platform };
  const { path } = descriptorEmitterRequestV1(products, intent);
  return missing(path, [".semio-artifact.json", descriptorEmitterBinaryNameV1(intent)]);
}

/** 🏭️ Runs the declared `generate` or generator requests of the mounted Rust modules that were missing at the scan, as neutral children of this launch. */
export async function ensurePlaygroundGeneratedInputsV1(workspace: string, invocation: ScriptInvocation, requests: readonly (readonly string[])[]): Promise<void> {
  if (requests.length === 0) return;
  const { runOwnedBuildChildInvocationV1 } = await import("../../../🏗️build/📥️caller/📤️child/🟦️.ts");
  const control = scriptCompilerAdmissionControlV1(invocation, "playground:generated-inputs", 0);
  for (const args of requests) await runOwnedBuildChildInvocationV1(workspace, args, invocation, control);
}

async function preparePlaygroundModels(workspace: string, invocation: ScriptInvocation, missing: ReadonlySet<string>, mode: "prototype" | "release", facet: "browser" | "model", source: RunSourceV1, emitterPin?: DescriptorEmitterPinV1, freshLane = false): Promise<void> {
  if (missing.size === 0) return;
  const { buildComponentClosureV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
  if (facet === "browser") {
    const { ensureNativeTranspileV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts");
    const control = scriptCompilerAdmissionControlV1(invocation, "playground:native-transpile", 0);
    await withOrdinaryDescriptorLaneV1(workspace, source.root, source.digest, invocation, control, lane => ensureNativeTranspileV1(workspace, invocation, control, process.env, source.root, undefined, lane));
  }
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  if (emitterPin === undefined && playgroundDescriptorEmitterMissingV1(products, mode, process.platform)) {
    const { buildDescriptorEmitterV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts");
    const control = scriptCompilerAdmissionControlV1(invocation, "playground:descriptor-emitter", 0);
    await withOrdinaryDescriptorLaneV1(workspace, source.root, source.digest, invocation, control, lane => buildDescriptorEmitterV1(workspace, invocation, control, undefined, undefined, source.root, lane));
  }
  const { repositoryCargoNetworkV1 } = await import("../../../📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
  const control = scriptCompilerAdmissionControlV1(invocation, "playground:components", 0);
  await buildComponentClosureV1(workspace, missing, {
    facet, invocation, snapshotSources: source.root, ...(emitterPin === undefined ? {} : { emitterPin }), ...(freshLane ? { freshLane: true } : {}),
    network: repositoryCargoNetworkV1(invocation, workspace),
    control,
  });
}

/** 📸️ Takes the one immutable managed checkout of the live tree that every compiling route of one playground build group reads (models, descriptor emitter, native transpile, native renderer and custom native host), after the declared generated inputs exist. Concurrent edits of the live tree can neither restart nor invalidate a build that runs from it, and everything the group publishes is built from the same sources.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts */
export async function withPlaygroundRunSourceV1<T>(workspace: string, invocation: ScriptInvocation, selection: Readonly<{ pluginIds: ReadonlySet<string>; generated: readonly (readonly string[])[]; cargo?: readonly Readonly<{ manifest: string; arguments: readonly string[] }>[] }>, body: (source: RunSourceV1) => Promise<T>): Promise<T> {
  await ensurePlaygroundGeneratedInputsV1(workspace, invocation, selection.generated);
  const [{ captureComponentRunSourceV1 }, { retryOnConcurrentEditV1 }] = await Promise.all([
    import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️capture/🟦️.ts"),
    import("../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts"),
  ]);
  const control = scriptCompilerAdmissionControlV1(invocation, "playground:run-source", 0);
  const source = await retryOnConcurrentEditV1("build", () => captureComponentRunSourceV1(workspace, { invocation, control, pluginIds: selection.pluginIds, ...(selection.cargo === undefined ? {} : { cargo: selection.cargo }) }), { signal: invocation.control.signal });
  return body(source);
}

/** 📦️ Builds the passes of one component group from one run source. */
export async function preparePlaygroundModelPassesV1(workspace: string, invocation: ScriptInvocation, passes: readonly Readonly<{ selected: ReadonlySet<string>; freshLane: boolean }>[], mode: "prototype" | "release", facet: "browser" | "model", generated: readonly (readonly string[])[], emitterPin?: DescriptorEmitterPinV1, sourceCut?:Readonly<{root:string;sha256:string}>): Promise<void> {
  const pluginIds = new Set(passes.flatMap(pass => [...pass.selected]));
  if(sourceCut!==undefined){
    scriptCompilerAdmissionControlV1(invocation,"playground:held-model-source",0);
    const authority=readNativeCallerAuthorityV1(invocation.capabilities);
    if(authority.role!=="build-orchestration"||authority.repositoryRoot!==resolve(workspace)||authority.originalRoot!==resolve(workspace)||authority.sourceRoot!==resolve(workspace))throw Error("Exact issued held MCP model required");
    const original=authority.original as NativeOrchestrationCallerV1;
    if(!Array.isArray(original.launches)||original.arguments[0]!=="repo"||JSON.stringify(original.arguments)!==JSON.stringify(original.selection)||!original.launches.some(launch=>JSON.stringify(launch)===JSON.stringify(original.arguments))||passes.length!==1||passes[0]!.freshLane||emitterPin!==undefined)throw Error("Exact issued held MCP model required");
    const [{admitHeldModelSourceV1},{holdRunSourceV1}]=await Promise.all([import("./🧱️stages/📸️source-cut.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts")]);
    invocation.control.signal.throwIfAborted();
    const source=await admitHeldModelSourceV1({workspace,argv:original.arguments.slice(1),pluginIds,mode,facet,sourceCut},holdRunSourceV1);
    invocation.control.signal.throwIfAborted();
    await preparePlaygroundModels(workspace,invocation,passes[0]!.selected,mode,facet,source,undefined,false);
    return;
  }
  if (pluginIds.size === 0) return;
  await withPlaygroundRunSourceV1(workspace, invocation, { pluginIds, generated }, async source => {
    for (const pass of passes) await preparePlaygroundModels(workspace, invocation, pass.selected, mode, facet, source, emitterPin, pass.freshLane);
  });
}

/** 🔏️ Binds a retained boot request to the issued original launch. */
export function requireRetainedPlaygroundBootRequestV1(workspace:string, invocation:ScriptInvocation, variant:string, mode:"prototype"|"release", sourceSnapshotDigest:string, emitterPin?:DescriptorEmitterPinV1, freshLane=false):void {
    const args = (readIssuedScriptProcessEnvelopeV1(invocation).capabilities as { arguments?: readonly string[] }).arguments;
    if (!Array.isArray(args) || args[0] !== "repo") throw refuseDevV1("invalid", "playground.stage-request-invalid", { stage: "boot-components" });
    const original = readOwnedBuildInvocationV1(workspace, invocation, args.slice(1));
    const request = rootDevPlaygroundRequestV1(args.slice(1));
    if (!request || request.sourceSnapshotDigest !== sourceSnapshotDigest || request.variant !== variant || request.profile !== mode || original.buildMode !== mode || emitterPin !== undefined || freshLane) throw refuseDevV1("invalid", "playground.stage-request-invalid", { stage: "boot-components" });
}

/** 📦️ Builds missing browser boot components through their managed driver using the original launch. */
export async function ensureBootComponents(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", generated: readonly (readonly string[])[], emitterPin?: DescriptorEmitterPinV1, freshLane = false, strategy: "grouped" | "per-component" = "grouped", sourceSnapshotDigest?: string): Promise<Readonly<{ componentIds: ReadonlySet<string>; restaged: boolean; sourceRoot?: string }>> {
  if (sourceSnapshotDigest !== undefined) requireRetainedPlaygroundBootRequestV1(workspace,invocation,variant,mode,sourceSnapshotDigest,emitterPin,freshLane);
  const { playgroundComponentClosureV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
  const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
  const modules = builtPluginModulesRootIn(workspace, mode);
  const boot = playgroundComponentClosureV1(variant, "boot");
  let owned: RunSourceV1 | undefined;
  if (sourceSnapshotDigest === undefined) {
    owned = await withPlaygroundRunSourceV1(workspace, invocation, { pluginIds: boot, generated }, async source => source);
    Object.assign(process.env, ownedSourceSnapshotEnvironmentV1(owned.root));
  }
  const selected = new Set(emitterPin === undefined ? missingPlaygroundBootComponentsV1(boot, id => stagedComponentFacts(modules, id)) : boot);
  const host = freshLane || strategy === "per-component" ? playgroundCatalog().find(row => row.variant === variant)?.pluginId : "";
  if ((freshLane || strategy === "per-component") && !host) throw refuseDevV1("failed","playground.missing-playground-host-component",{variant:String(variant)});
  const passes = playgroundComponentPassesV1(host ?? "", selected, freshLane, strategy);
  if (passes.length) await ensurePlaygroundGeneratedInputsV1(workspace, invocation, generated);
  const run = (source: RunSourceV1) => runPlaygroundComponentPassesV1(passes, emitterPin !== undefined,
    ids => new Set([...ids].filter(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}).kind !== "prepared")),
    (ids, fresh) => preparePlaygroundModels(workspace, invocation, ids, mode, "browser", source, emitterPin, fresh));
  if (passes.length && sourceSnapshotDigest !== undefined) {
    const { withManagedCheckoutCargoRegistrySourceV1 } = await import("../../../🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts");
    const control=scriptCompilerAdmissionControlV1(invocation,"playground:retained-source",0);
    await withManagedCheckoutCargoRegistrySourceV1(workspace,sourceSnapshotDigest,invocation,control,run);
  } else if (owned && passes.length) await run(owned);
  return { componentIds: boot, restaged: passes.length > 0, ...(owned ? { sourceRoot: owned.root } : {}) };
}

import {withOrdinaryDescriptorLaneV1} from "../../../⚡️caching/📦️artifacts/🏗️native-build/📸️ordinary-lane/🟦️.ts";
import {runSourceWgpuCargoSelectionV1,WGPU_RENDERER} from "./🧊️wgpu/📋️selection/🟦️.ts";
import type {RepositoryCompilerStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import { refuseDevV1, sayDevV1 } from "../📖️texts/🟦️.ts";
export {preparedWgpuCargoSelectionV1} from "./🧊️wgpu/📋️selection/🟦️.ts";

type VerifiedWgpuRendererV1=Readonly<{directory:string;files:readonly Readonly<{path:string;sha256:string}>[]}>;

async function verifiedWgpuRendererWasmV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", outputDirectory: string, prepared?: Readonly<{cut:PlaygroundSourceCutV1;control:ResourceLeaseControl}>, held?: Readonly<{compiler:RepositoryCompilerStoreV1;control:ResourceLeaseControl}>): Promise<VerifiedWgpuRendererV1|undefined> {
  if (prepared) requireOwnedPlaygroundSourceCutControlV1(invocation,prepared.cut,prepared.control);
  const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
  const [{ withRepositoryCompilerStoreV1 }, { cargoDirectories }, { createIssuedResourceControlV1, scriptInvocationEnvironment }, { verifyWgpuCompilerStoreV1 }, { findCurrentLaneWasmV1 }, { runtimeWasmObservationCurrentV1, runtimeCargoObservationCurrentV1 }, { CurrentPhysicalOwnerV1 }, { cargoProvenancePhysicalControlV1 }, { unitCacheRootV1 }, { laneBuildDirectoryOwnedV1 }, { cargoWorkspaceForManifest }] = await Promise.all([
    import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"),
    import("../../../⚡️caching/🦀️cargo/🗂️directories/🟦️.ts"),
    import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
    import("./🧊️wgpu/🟦️.ts"),
    import("../../../🔍️discovery/🕸️runtime/🔎️verification/🛤️wasm-lanes/🟦️.ts"),
    import("../../../🔍️discovery/🕸️runtime/🔎️verification/🟦️.ts"),
    import("../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts"),
    import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"),
    import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"),
    import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts"),
    import("../../../🗂️workspaces/🦀️cargo/🟦️.ts"),
  ]);
  const renderer = join(workspace, WGPU_RENDERER), manifest = join(renderer, "🧩️component/📦️packages/🦀️rust/Cargo.toml"), owner = join(renderer, "🏗️compiler/🌐️wasm/📜️script.ts");
  const codeRoot = readNativeCallerAuthorityV1(invocation.capabilities).codeRoot;
  const sourceRoot=prepared?.cut.sourceRoot??workspace;
  const taxonomy = JSON.parse(readFileSync(join(sourceRoot, library, "🔣️taxonomy.json"), "utf8"));
  const fixtureCollections = ["fixtures", "test-tube-fixtures"].flatMap(id => ["fixtures", "examples"].filter(slug => new RegExp(taxonomy.semanticDirectoryKinds[id].slugPattern, "u").test(slug)).map(slug => taxonomy.semanticDirectoryKinds[id].emoji + slug));
  const verify = async (compiler:RepositoryCompilerStoreV1, phaseControl:ResourceLeaseControl) => verifyWgpuCompilerStoreV1(compiler.storage, async () => {
    const environment = compiler.environment, directories = cargoDirectories(workspace, environment);
    const control = cargoProvenancePhysicalControlV1({ cancelled: () => phaseControl.signal.aborted, deadlineMs: 86_400_000, remainingMs: () => phaseControl.remainingMilliseconds(), onProgress: () => {} });
    const physical = new CurrentPhysicalOwnerV1(workspace, control), cacheRoot = unitCacheRootV1(compiler.root);
    const compilerContext={buildDirectory:directories.build,buildOwned:(directory:string)=>laneBuildDirectoryOwnedV1(cacheRoot,directory),cargoHome:resolve(environment.CARGO_HOME!),fixtureCollections,...prepared?{checksumOrigin:workspace}:{}};
    const compilerCurrent = (observation: Parameters<typeof runtimeCargoObservationCurrentV1>[0], current: Parameters<typeof runtimeCargoObservationCurrentV1>[1]["physical"], verifiedRoot?:string) => runtimeCargoObservationCurrentV1(observation, { ...compilerContext, root: verifiedRoot??workspace, cwd: observation.cwd, outDirectory: "", physical: current });
    const workspaceManifest=resolve(workspace,cargoWorkspaceForManifest(sourceRoot,relative(workspace,manifest).replaceAll("\\","/")).manifest);
    const current = await findCurrentLaneWasmV1(cacheRoot, (receipt: Parameters<typeof runtimeWasmObservationCurrentV1>[0]) => held && !resolve(receipt.compiler.path).startsWith(resolve(held.compiler.buildDirectory)+sep) ? Promise.resolve(undefined) : runtimeWasmObservationCurrentV1(receipt, { root: workspace, codeRoot, profile: mode, manifest, workspaceManifest, outputDirectory, owner, physical, compilerCurrent,...prepared?{sourceCut:{kind:"owned" as const,invocation,cut:prepared.cut,control:phaseControl,compiler:compilerContext}}:{} }));
    if(!current)return;
    return Object.freeze({directory:current.receipt.outputDirectory,files:Object.freeze(current.receipt.outputs.map(file=>Object.freeze({path:file.path,sha256:file.sha256})))});
  });
  return held ? verify(held.compiler,held.control) : withRepositoryCompilerStoreV1(workspace, mode, prepared?.control??createIssuedResourceControlV1(invocation, "playground:wgpu-witness", 0), scriptInvocationEnvironment(invocation, process.env), verify);
}

export async function currentWgpuRendererWasmV1(workspace:string,invocation:ScriptInvocation,mode:"prototype"|"release",outputDirectory:string):Promise<boolean>{
  return (await verifiedWgpuRendererWasmV1(workspace,invocation,mode,outputDirectory))!==undefined;
}

/** 🧰️ Prepares the generated browser inputs before either renderer build path. */
export async function ensureWgpuBrowserInputsV1(workspace: string, invocation: ScriptInvocation, generated: readonly (readonly string[])[]): Promise<void> {
  await ensurePlaygroundGeneratedInputsV1(workspace, invocation, generated);
  const renderer = join(workspace, WGPU_RENDERER);
  const rustOwner = join(renderer, "📦️packages/🦀️rust");
  const { ensureWgpuBrowserPublicationsV1 } = await import("./🧊️wgpu/🟦️.ts");
  const { renderBrowserBoot } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⚙️browser-build/🟦️.ts");
  const { GenerateBrowserBootScript, GenerateRendererBootScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⚙️browser-build/📜️script.ts");
  const { renderFrameWorker, generateFrameWorker } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts");
  const nodeOwner = join(renderer, "📦️packages/🟦️typescript");
  await ensureWgpuBrowserPublicationsV1([
    { render: () => renderBrowserBoot(rustOwner, workspace), generate: () => new GenerateBrowserBootScript(rustOwner, workspace, invocation).run([]) },
    { render: () => renderFrameWorker(nodeOwner), generate: () => generateFrameWorker(nodeOwner) },
    { render: () => renderBrowserBoot(rustOwner, workspace, "renderer-boot"), generate: () => new GenerateRendererBootScript(rustOwner, workspace, invocation).run([]) },
  ], path => {
    const kind = playgroundPhysicalKindV1(path);
    if (kind === null) return undefined;
    if (kind !== "file") throw refuseDevV1("invalid","playground.expected-a-physical-playground-publication-file");
    return readFileSync(path, "utf8");
  }, async () => {
    const { GenerateAxesScript } = await import("../../../../../../../🔨️modules/🖱️ui/🎚️axes/🏭️generate/🟦️.ts");
    new GenerateAxesScript(join(workspace, "🧰️framework/🔨️modules/🖱️ui/📦️packages/🦀️rust"), workspace, invocation).run();
  });
}

async function ensureWgpuRenderer(workspace: string, invocation: ScriptInvocation, argv: readonly string[], mode: "prototype" | "release", generated: readonly (readonly string[])[]): Promise<string> {
  await ensureWgpuBrowserInputsV1(workspace,invocation,generated);
  return withPlaygroundRunSourceV1(workspace, invocation, { pluginIds: new Set(), generated, cargo: [runSourceWgpuCargoSelectionV1(workspace)] }, async source => {
    await ensureRunSourceWgpuRendererV1(workspace, invocation, mode, argv, source);
    return source.digest;
  });
}

/** 📸️ Builds or validates the renderer under the exact held playground cut. */
export async function ensurePreparedWgpuRendererV1(workspace:string,invocation:ScriptInvocation,mode:"prototype"|"release",cut:PlaygroundSourceCutV1,control:ResourceLeaseControl):Promise<VerifiedWgpuRendererV1>{
  requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control);
  const renderer=join(workspace,WGPU_RENDERER),rustOwner=join(renderer,"📦️packages/🦀️rust");
  const {rendererWasmPublicationV1}=await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📦️publication/🟦️.ts");
  const publication=rendererWasmPublicationV1(repositoryCachePartitionRootDataV1(workspace,"products"),{version:1,owner:relative(workspace,rustOwner).split(sep).join("/"),mode,sourceDigest:cut.sourceDigest});
  const {ensureWgpuRendererPublicationV1}=await import("./🧊️wgpu/🟦️.ts");
  let verified:VerifiedWgpuRendererV1|undefined;
  const build=async(freshLane:boolean)=>{
    const {BuildScript}=await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📜️script.ts");
    await new BuildScript(rustOwner,workspace,invocation).runWithPreparedSourceCutV1(mode,cut,control,freshLane,async(compiler,phase)=>{verified=await verifiedWgpuRendererWasmV1(workspace,invocation,mode,publication.directory,{cut,control},{compiler,control:phase});});
  };
  await ensureWgpuRendererPublicationV1(
    async()=>{if(!verified)verified=await verifiedWgpuRendererWasmV1(workspace,invocation,mode,publication.directory,{cut,control});return verified!==undefined;},
    ()=>build(false),
    ()=>build(true),
  );
  requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control);
  if(!verified)throw refuseDevV1("invalid","playground.actual-verified-renderer-publication-required");
  return verified;
}

/** 📸️ Builds or validates the browser renderer from the run source one playground run holds, published under its snapshot digest. */
export async function ensureRunSourceWgpuRendererV1(workspace:string,invocation:ScriptInvocation,mode:"prototype"|"release",argv:readonly string[],source:RunSourceV1):Promise<VerifiedWgpuRendererV1>{
  const {withHeldRunSourceCutV1}=await import("../📸️cut/🟦️.ts");
  return withHeldRunSourceCutV1(workspace,invocation,argv,source,(cut,control)=>ensurePreparedWgpuRendererV1(workspace,invocation,mode,cut,control));
}

/** 🔍️ Refuses a live WGPU start when current boot bytes do not match its activation receipt. */
export async function verifyLiveWgpuActivationV1(workspace:string,invocation:ScriptInvocation,variant:string,mode:"prototype"|"release",required:ReadonlySet<string>):Promise<void>{
  if(!required.size || !(variant==="generation3d" || variant==="shooting"&&mode==="prototype"))throw refuseDevV1("invalid","playground.exact-generation3d-boot-selection-required");
  const {createHash}=await import("node:crypto");
  const {withRepositoryCacheStoreV1}=await import("../../../📦️packages/🟦️typescript/💾️storage/🟦️.ts");
  const {withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1,artifactsStorageSchema}=await import("../../../📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
  const {componentModuleOwnerV1}=await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts");
  const {artifactFiles,readArtifactBytesV1}=await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts");
  const {activationFilesDigest}=await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts");
  const {frameworkOsViteArtifactInputsV1}=await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts");
  const {matchesInstalledExtensionV1,installedExtensionBytesMatchV1}=await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/📥️installation/🪪️readiness/🟦️.ts");
  const {EXTENSION_INSTALL_META}=await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts");
  const {MODULE_EXTENSION_ROUTE,MODULE_BRIDGE_FILE}=await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts");
  const modules = builtPluginModulesRootIn(workspace, mode);
  const runtime = developmentRuntimeRoot(workspace, variant, mode, "wgpu"), receiptRoot = join(runtime, "activation");
  const inventory = runtimeCatalogBuildInventoryV1(), entries = [...inventory.plugins, ...inventory.extensions];
  const selected = [...required].map(id => {
    const rows = entries.filter(row => row.pluginId === id);
    if (rows.length !== 1 || !rows[0]!.directoryName) throw refuseDevV1("invalid","playground.exact-wgpu-boot-catalog-entry-required",{id:String(id)});
    return rows[0]!;
  });
  const policy = artifactsStorageSchema.definitions.Protocol.const;
  const request = (path: string, owner: string) => ({version: 1 as const, path, owner, maximumBytes: policy.maximumOutputBytes, maximumFiles: policy.maximumFiles});
  const products = repositoryCachePartitionRootDataV1(workspace, "products"), fontPath = fontAssetPublicationRootV1(products, mode);
  const font = frameworkOsViteArtifactInputsV1(products, {version: 1, mode, renderer: "wgpu", command: "serve", engines: "none"}).find(row => row.path === fontPath);
  if (!font) throw refuseDevV1("invalid","playground.declared-wgpu-font-artifact-required");
  const requests = [
    font,
    request(join(modules, PREVIEW2_VENDOR_RELATIVE), "browser-support:preview2"),
    request(join(modules, MODULE_SHARD_DIRECTORY), "browser-support:shard"),
    ...selected.map(row => request(join(modules, row.directoryName!), componentModuleOwnerV1(row.cratePath))),
    ...selected.filter(row => row.role === "extension").map(row => request(join(runtime, "extensions", row.directoryName!), "development-extension:" + row.pluginId)),
  ];
  const control = scriptCompilerAdmissionControlV1(invocation, "wgpu:activation-identity", 0);
  await withRepositoryCacheStoreV1(workspace, "products", invocation, control, (store, phase) => withRepositoryArtifactGroupV1({workspace, invocation, storage: store.storage, control: store.control, phaseControl: phase, requests}, reader => withRepositoryArtifactGroupTaskV1(reader, invocation, async group => {
    const receipt = readActivationReceipt(receiptRoot), saved = JSON.stringify(receipt);
    if (playgroundActivationRequiredV1(variant, mode, required, receipt)) throw refuseDevV1("invalid","playground.wgpu-activation-receipt-omits-required-boot-components");
    const member = (path: string) => {
      const found = group.artifacts.find(row => row.path === path);
      if (!found) throw refuseDevV1("invalid","playground.exact-wgpu-activation-artifact-required");
      return found;
    };
    const support = new Map<string, string>();
    for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) {
      for (const [name, path] of artifactFiles(member(join(modules, directory)).path)) support.set(join(directory, name), path);
    }
    support.set(FONT_ASSET, join(member(fontPath).path, FONT_ASSET));
    const supportDigest = await activationFilesDigest(support, group.control.signal);
    for (const row of selected) {
      const component = member(join(modules, row.directoryName!));
      const digest = await activationFilesDigest(artifactFiles(component.path), group.control.signal);
      const expected = createHash("sha256").update(supportDigest + digest).digest("hex");
      const activated = receipt.plugins.find(value => value.pluginId === row.pluginId);
      if (!activated || activated.artifactSha256 !== expected) throw refuseDevV1("invalid","playground.wgpu-activation-artifact-differs",{pluginId:String(row.pluginId)});
      if (row.role !== "extension") continue;
      const installed = member(join(runtime, "extensions", row.directoryName!));
      const expectedFiles = [...component.files, EXTENSION_INSTALL_META].sort();
      if (JSON.stringify([...installed.files].sort()) !== JSON.stringify(expectedFiles)) throw refuseDevV1("invalid","playground.wgpu-extension-roster-differs",{pluginId:String(row.pluginId)});
      const metadataBytes = await readArtifactBytesV1(join(installed.path, EXTENSION_INSTALL_META), policy.maximumManifestBytes, group.control.signal);
      const metadata = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(metadataBytes));
      const identity = {...activated, directoryName: row.directoryName!, moduleUrl: `${MODULE_EXTENSION_ROUTE}/${row.directoryName}/${MODULE_BRIDGE_FILE}`};
      if (!matchesInstalledExtensionV1(metadata, identity, installed.files.includes(MODULE_BRIDGE_FILE)) || !await installedExtensionBytesMatchV1(component.path, installed.path, group.control.signal)) throw refuseDevV1("invalid","playground.wgpu-extension-installation-differs",{pluginId:String(row.pluginId)});
    }
    await group.recheck();
    if (JSON.stringify(readActivationReceipt(receiptRoot)) !== saved) throw refuseDevV1("failed","playground.wgpu-activation-receipt-changed-during-verification");
  })));
}

async function serveRetainedWgpuRendererV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[],digest:string,existingOnly:boolean):Promise<void>{
  const {checkoutSnapshotBaseV1,checkoutSnapshotIdV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
  const {withHeldRunSourceCutV1}=await import("../📸️cut/🟦️.ts");
  const {rendererWasmPublicationV1}=await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📦️publication/🟦️.ts");
  const root=join(checkoutSnapshotBaseV1(workspace),checkoutSnapshotIdV1(digest));
  await withHeldRunSourceCutV1(workspace,invocation,argv,{root,origin:workspace,digest},async(cut,control)=>{
    const variant="shooting",mode="prototype";
    const rustOwner=join(WGPU_RENDERER,"📦️packages/🦀️rust");
    const publication=rendererWasmPublicationV1(repositoryCachePartitionRootDataV1(workspace,"products"),{version:1,owner:rustOwner.split(sep).join("/"),mode,sourceDigest:cut.sourceDigest});
    const renderer=existingOnly
      ? await verifiedWgpuRendererWasmV1(workspace,invocation,mode,publication.directory,{cut,control})
      : await ensurePreparedWgpuRendererV1(workspace,invocation,mode,cut,control);
    if(!renderer)throw Error("Exact retained WGPU renderer publication required");
    const contract=await hostGuestContractIdentityV1(cut.sourceRoot,control.signal);
    const verifyContract=async()=>{
      if((await hostGuestContractIdentityV1(workspace,control.signal)).digest!==contract.digest)throw Error("Retained WGPU renderer and live host-guest contracts differ");
    };
    await verifyContract();
    const {playgroundComponentClosureV1}=await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
    const {stagedComponentFacts}=await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
    const boot=playgroundComponentClosureV1(variant,"boot"), modules=builtPluginModulesRootIn(workspace,mode);
    const verifyBoot=()=>requireBootVerdictsV1(boot,[...boot].map(id=>preparedComponentVerdict(stagedComponentFacts(modules,id,workspace),process.env)),id=>join(modules,moduleDirectoryName(id,runtimeCatalogBuildInventoryV1().moduleDirectories)));
    verifyBoot();
    const {ActivationScript}=await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts");
    const project=join(workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
    await new ActivationScript(project,workspace,invocation).run([variant,"wgpu",mode]);
    verifyBoot();
    await verifyLiveWgpuActivationV1(workspace,invocation,variant,mode,boot);
    await verifyContract();
    const playground=playgroundCatalog().find(row=>row.variant===variant);
    if(!playground)throw refuseDevV1("failed","playground.missing-generated-playground",{variant});
    const {ServeScript}=await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts");
    const args=[variant,mode,"--port",String(playground.ports.wgpu)];
    if(playground.compositionConfigPath!==undefined)args.push("--composition",playground.compositionConfigPath);
    const rendererDigests=new Map(renderer.files.map(file=>[relative(renderer.directory,file.path).split(sep).join("/"),file.sha256]));
    await new ServeScript(join(workspace,WGPU_RENDERER,"🌐️server"),workspace,invocation).runWithRunSourceRendererV1(args,cut.sourceDigest,rendererDigests);
  });
}

async function serveWgpuPlayground(workspace: string, invocation: ScriptInvocation, argv: readonly string[], variant: string, mode: "prototype" | "release", restaged: boolean, required?: Readonly<{componentIds: ReadonlySet<string>; generated: readonly (readonly string[])[]; hostId: string; freshLane: boolean; strategy: "grouped" | "per-component"; emitterPin?: DescriptorEmitterPinV1}>, rendererDigest?: string): Promise<void> {
  const playground = playgroundCatalog().find(row => row.variant === variant);
  if (!playground) throw refuseDevV1("failed","playground.missing-generated-playground",{variant:String(variant)});
  const runtime = developmentRuntimeRoot(workspace, variant, mode, "wgpu");
  const activationRoot = join(runtime, "activation");
  let activate = restaged || publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]);
  const attempt = async () => {
    if (required) {
      const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
      const modules = builtPluginModulesRootIn(workspace, mode);
      const verdicts = [...required.componentIds].map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}));
      requireBootVerdictsV1(required.componentIds, verdicts, id => join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories)));
      if (!activate && playgroundActivationRequiredV1(variant, mode, required.componentIds, publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot))) activate = true;
    }
    if (activate) {
      const bundle = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
      const lane = [variant, "wgpu", mode];
      const { PreparationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🧰️preparation/🟦️.ts");
      const { ActivationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts");
      await new PreparationScript(bundle, workspace, invocation).run(lane);
      const script = new ActivationScript(bundle, workspace, invocation);
      if (required) await script.runWithRequired(lane, required.componentIds);
      else await script.run(lane);
    }
    if (required) {
      rendererDigest = await ensureWgpuRenderer(workspace, invocation, argv, mode, required.generated);
      const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
      const modules = builtPluginModulesRootIn(workspace, mode);
      const verdicts = [...required.componentIds].map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}));
      requireBootVerdictsV1(required.componentIds, verdicts, id => join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories)));
      if (playgroundActivationRequiredV1(variant, mode, required.componentIds, publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot))) throw refuseDevV1("invalid","playground.activation-receipt-omits-required-boot-components");
      await verifyLiveWgpuActivationV1(workspace,invocation,variant,mode,required.componentIds);
    }
  };
  if (required) {
    const refresh = async () => {
      const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
      const modules = builtPluginModulesRootIn(workspace, mode);
      const rows = [...required.componentIds].map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}));
      const decision = requiredBootDecisionV1(required.componentIds, rows);
      if (decision.action === "refuse") requireBootVerdictsV1(required.componentIds, rows, id => join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories)));
      const selected = new Set(decision.stale);
      await preparePlaygroundModelPassesV1(workspace, invocation, playgroundComponentPassesV1(required.hostId, selected, required.freshLane && selected.has(required.hostId), required.strategy), mode, "browser", required.generated, required.emitterPin);
      activate = true;
    };
    await retryRequiredActivationV1(required.componentIds, attempt, refresh, {signal: invocation.control.signal});
  } else await attempt();
  const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts");
  const args = [variant, mode, "--port", String(playground.ports.wgpu)];
  if (playground.compositionConfigPath !== undefined) args.push("--composition", playground.compositionConfigPath);
  const server = new ServeScript(join(workspace, WGPU_RENDERER, "🌐️server"), workspace, invocation);
  if (rendererDigest === undefined) await server.run(args);
  else await server.runWithRunSourceRendererV1(args, rendererDigest);
}

/** 🎮️ Serves only the already-activated source cut received from the parent. */
export async function serveReceivedWgpuPlaygroundV1(workspace:string,invocation:ScriptInvocation,variant:string,mode:"prototype"|"release",cut:PlaygroundSourceCutV1,control:ResourceLeaseControl):Promise<void>{
  requireReceivedPlaygroundCutControlV1(invocation,cut,control);
  const playground=playgroundCatalog().find(row=>row.variant===variant);
  if(!playground)throw refuseDevV1("failed","playground.missing-generated-playground",{variant:String(variant)});
  const args=[variant,mode,"--port",String(playground.ports.wgpu)];
  if(playground.compositionConfigPath!==undefined)args.push("--composition",playground.compositionConfigPath);
  const root=requireReceivedPlaygroundExecutionRootV1(invocation,cut);
  const {ServeScript}=await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts");
  await new ServeScript(join(root,WGPU_RENDERER,"🌐️server"),workspace,invocation).runWithPreparedCutV1(args,cut,control);
}

/** 🏗️ The Cargo manifest and arguments of the native executable one playground launches: the default wgpu renderer or its declared custom host. */
async function playgroundNativeExecutableCargoV1(workspace: string, mode: "prototype" | "release", host: unknown): Promise<Readonly<{ manifest: string; arguments: readonly string[] }>> {
  if (host === undefined) {
    const { nativeRendererCargoArgumentsV1 } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🦀️native/📜️script.ts");
    return { manifest: join(workspace, WGPU_RENDERER, "📦️packages/🦀️rust/Cargo.toml"), arguments: nativeRendererCargoArgumentsV1(mode) };
  }
  const { host: declared } = nativeHostTaskV1(host, mode, nativeHostFilesystemViewV1(workspace));
  return { manifest: join(workspace, declared.cratePath, "Cargo.toml"), arguments: ["-p", declared.package, "--bin", declared.binary] };
}

async function buildPlaygroundNativeHost(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", host: unknown, source: RunSourceV1): Promise<void> {
  const { repositoryCargoNetworkV1 } = await import("../../../📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
  if (host === undefined) {
    const { buildNativeRenderer } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🦀️native/📜️script.ts");
    const rust = join(workspace, WGPU_RENDERER, "📦️packages/🦀️rust");
    await buildNativeRenderer(rust, mode, workspace, scriptCompilerAdmissionControlV1(invocation, "playground:native-renderer", 0), repositoryCargoNetworkV1(invocation, workspace), invocation, source);
    return;
  }
  const recipe = nativeHostTaskV1(host, mode, nativeHostFilesystemViewV1(workspace));
  const identity = await hostGuestContractIdentityV1(source.root, invocation.control.signal);
  const declaration = { workspaceRoot: workspace, projectRoot: recipe.host.cratePath, target: recipe.host.target, outputs: recipe.outputs };
  const issued = issueStoreReceiptV1(declaration), startedAtMs = Date.now();
  const label = "playground:native-host";
  const phase = nativeCallerPhaseV1(invocation, workspace, scriptCompilerAdmissionControlV1(invocation, label, 0));
  const sourceEdit = createNativeHostSourceEditReceiverV1(workspace);
  const environment = { ...process.env, ...issued, ...sourceEdit.environment, ...runSourceEnvironmentV1(source), SEMIO_WORKSPACE_ROOT: workspace, SEMIO_BUILD_MODE: mode, SEMIO_TASK_PROJECT: recipe.host.project, SEMIO_TASK_TARGET: recipe.host.target };
  try {
    await phase.advance(label);
    await runOwnedCommand(process.execPath, [join(workspace, recipe.script), ...recipe.arguments], join(workspace, recipe.host.cratePath), label, 0, { ...phase.options(environment), deadline: phase.leaseControl, onLine: sourceEdit.observe });
    phase.budget();
    if ((await hostGuestContractIdentityV1(source.root, invocation.control.signal)).digest !== identity.digest) throw refuseDevV1("failed","playground.host-guest-contract-sources-changed-during-the");
    await settleStoreReceiptV1(declaration, issued, { succeeded: true, startedAtMs });
    const binary = playgroundNativeHostArtifactV1(workspace, host, mode);
    if (binary === undefined) throw refuseDevV1("failed","playground.native-host-artifact-absent-after-its-build");
    writeFileSync(join(dirname(binary), HOST_GUEST_CONTRACT_RECORD_FILE), encodeHostGuestContractIdentityV1(identity));
  } catch (error) {
    await settleStoreReceiptV1(declaration, issued, { succeeded: false, startedAtMs }).catch(secondary => {
      throw new AggregateError([error, secondary], "Native host build and receipt retirement failed");
    });
    if (!phase.leaseControl.signal.aborted) throw sourceEdit.restore(error) ?? error;
    throw error;
  }
}

async function prepareNativeRuntimeAssets(workspace: string): Promise<void> {
  const { RUNTIME_ASSET_CHANNELS } = await import("../../../../../../../🔨️modules/🖼️canvas/🔌️runtime-assets/🟦️.ts");
  for (const { id, directory, files } of RUNTIME_ASSET_CHANNELS) {
    const path = join(workspace, directory);
    if (!publicationMissing(path, files)) continue;
    if (id === "icon-pack") {
      const { renderCatalogArtifacts } = await import("../../../../../../../🔨️modules/🖼️assets/📦️packages/🟦️typescript/🔣️icons/🏗️builder/📽️projection/🟦️.ts");
      const { writeAssetArtifacts } = await import("../../../../../../../🔨️modules/🖼️assets/📦️packages/🟦️typescript/🏗️builder/📦️publication/🟦️.ts");
      writeAssetArtifacts(renderCatalogArtifacts("rust"));
    }
    if (publicationMissing(path, files)) throw refuseDevV1("failed","playground.missing-native-runtime-assets-in",{directory:String(directory)});
  }
}

async function retainedNativeModelDirectoryV1(products: string, mode: "prototype" | "release", entry: { pluginId: string; cratePath: string }): Promise<{ directory: string } | "absent" | "incomplete"> {
  const { componentModelLayoutV1, componentModelGenerationPathV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts");
  const { readComponentModelHeadFileV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/🧭️head/🟦️.ts");
  const { default: modelSchema } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/🧬️schema/🔣️.json", { with: { type: "json" } });
  const layout = componentModelLayoutV1(products, { version: 1, mode, pluginId: entry.pluginId, cratePath: entry.cratePath });
  const head = await readComponentModelHeadFileV1(layout.head);
  if (!head) return "absent";
  const directory = componentModelGenerationPathV1(layout, head.generation);
  return publicationMissing(directory, [".semio-artifact.json", ...Object.values(modelSchema.definitions.Protocol.const)]) ? "incomplete" : { directory };
}

async function retainedNativeModelStateV1(products: string, mode: "prototype" | "release", entry: { pluginId: string; cratePath: string }, sourceRoot: string): Promise<NativeServeExistingFactsV1["models"][number]["state"]> {
  const { readComponentSourceVerdictV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
  const retained = await retainedNativeModelDirectoryV1(products, mode, entry);
  return typeof retained === "string" ? retained : readComponentSourceVerdictV1(retained.directory, sourceRoot).kind;
}

async function runNativePlayground(workspace: string, invocation: ScriptInvocation, request: PlaygroundServeRequestV1, generated: readonly (readonly string[])[], sourceRoot = workspace): Promise<void> {
  const { variant, profile: mode, freshLane = false } = request;
  const { withPlaygroundSessionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  const { missing, host } = await withPlaygroundSessionV1(workspace, invocation, variant, async (session, projection) => {
    const row = projection.playgrounds.find(playground => playground.variant === variant);
    if (!row) throw refuseDevV1("failed","playground.missing-native-playground",{variant:String(variant)});
    const missing = new Set<string>();
    for (const { pluginId } of session.plugins) {
      const entry = projection.entries.find(candidate => candidate.pluginId === pluginId);
      if (!entry) throw refuseDevV1("failed","playground.missing-native-component-declaration",{pluginId:String(pluginId)});
      if (await retainedNativeModelStateV1(products, mode, entry, sourceRoot) !== "current") missing.add(pluginId);
    }
    return { missing, host: row.nativeHost };
  });
  const target = freshLane ? playgroundCatalog().find(row => row.variant === variant)?.pluginId : "";
  if (freshLane && !target) throw refuseDevV1("failed","playground.missing-playground-host-component",{variant:String(variant)});
  const passes = playgroundComponentPassesV1(target ?? "", missing, freshLane);
  const pluginIds = new Set(passes.flatMap(pass => [...pass.selected]));
  const executable = await playgroundNativeExecutableCargoV1(workspace, mode, host);
  const { publishNativePlaygroundRuntimeV1 } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🟦️.ts");
  await withPlaygroundRunSourceV1(workspace, invocation, { pluginIds, generated, cargo: [executable] }, async source => {
    for (const pass of passes) await preparePlaygroundModels(workspace, invocation, pass.selected, mode, "model", source, undefined, pass.freshLane);
    await publishNativePlaygroundRuntimeV1(workspace, invocation, variant, invocation.control.signal);
    await buildPlaygroundNativeHost(workspace, invocation, mode, host, source);
  });
  const { runRunScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts");
  await runRunScript({ root: join(workspace, WGPU_RENDERER, "⌨️native-entrypoint"), repoRoot: workspace, invocation }, nativePlaygroundRunArgumentsV1(request));
}

/** 🚀️ Launches the last published native model and renderer without any build, or refuses with a typed message; stale evidence follows the build route's SEMIO_DEV_STALE_COMPONENT_POLICY.
 * @see ../🎮️playground/🚀️serve-existing/🧬️schema/🔣️.json */
async function serveExistingNativePlaygroundV1(workspace: string, invocation: ScriptInvocation, request: PlaygroundServeRequestV1): Promise<void> {
  const { variant, profile: mode } = request;
  const { staleComponentPolicyV1 } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts");
  const { withPlaygroundSessionV1, retainedPlaygroundSessionProjectionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
  const { catalogReceiptCurrentV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts");
  const { registryCatalogInputView } = await import("../../../📦️packages/🟦️typescript/📇️inventory/🟦️.ts");
  const { TAXONOMY } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  const policy = request.drawAuthoredRaster ? "refuse" : staleComponentPolicyV1(process.env);
  const sourceRoot = readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot;
  const owner = await selectPlaygroundCatalogProviderV1(workspace, runtimeCatalogProjectionRootV1());
  const catalogRoot = join(workspace, owner.publication.outputRoot);
  const catalogFiles = [GENERATED_PLUGINS_PROJECTION, GENERATED_PLAYGROUNDS_PROJECTION, "📣️publication.json", "🦀️catalog.json"];
  const catalog = publicationMissing(catalogRoot, catalogFiles) ? "missing" : catalogReceiptCurrentV1(workspace, catalogRoot, registryCatalogInputView(workspace, TAXONOMY)) ? "current" : "stale";
  const facts = { policy, catalog, session: "missing", models: [], renderer: "absent", pair: { state: "unattested", subjects: [] } } as { -readonly [K in keyof NativeServeExistingFactsV1]: NativeServeExistingFactsV1[K] };
  const refuse = () => requireNativeServeExistingV1(planNativeServeExistingV1(facts));
  if (catalog === "missing") refuse();
  process.env.SEMIO_PLUGIN_CATALOG = catalogRoot;
  const sessionRoot = join(playgroundSessionsRootV1(workspace, mode), variant);
  if (!publicationMissing(sessionRoot, [".semio-artifact.json"]) && await retainedPlaygroundSessionProjectionV1(workspace, invocation, variant)) facts.session = "retained";
  if (facts.session === "missing") refuse();
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  const directories = new Map<string, string>();
  const host = await withPlaygroundSessionV1(workspace, invocation, variant, async (session, projection) => {
    const row = projection.playgrounds.find(playground => playground.variant === variant);
    if (!row) throw refuseDevV1("failed","playground.missing-native-playground",{variant:String(variant)});
    facts.models = await Promise.all(session.plugins.map(async ({ pluginId }) => {
      const entry = projection.entries.find(candidate => candidate.pluginId === pluginId);
      if (!entry) throw refuseDevV1("failed","playground.missing-native-component-declaration",{pluginId:String(pluginId)});
      const retained = await retainedNativeModelDirectoryV1(products, mode, entry);
      if (typeof retained !== "string") directories.set(pluginId, retained.directory);
      return { pluginId, state: await retainedNativeModelStateV1(products, mode, entry, sourceRoot) };
    }));
    return row.nativeHost;
  });
  const renderer = await nativeRendererContractIdentityV1(workspace, invocation, mode, host);
  facts.renderer = renderer === undefined ? "absent" : "published";
  if (renderer !== undefined && !facts.models.some(model => model.state === "absent" || model.state === "incomplete" || model.state === "unattested")) {
    const models = await Promise.all([...directories].map(async ([pluginId, directory]) => ({ pluginId, digest: (await readHostGuestContractIdentityV1(directory))?.digest ?? null })));
    facts.pair = judgeNativeServeExistingPairV1({ renderer: renderer.digest, models });
  }
  for (const warning of refuse()) sayDevV1("playground.serve-existing-serves-stale-by-semio-dev",{warning:String(warning)},"warn");
  const { publishNativePlaygroundRuntimeV1 } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🟦️.ts");
  await publishNativePlaygroundRuntimeV1(workspace, invocation, variant, invocation.control.signal);
  const { runRunScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts");
  await runRunScript({ root: join(workspace, WGPU_RENDERER, "⌨️native-entrypoint"), repoRoot: workspace, invocation }, nativePlaygroundRunArgumentsV1(request));
}

async function nativeRendererContractIdentityV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", host: unknown): Promise<Readonly<{ digest: string | null }> | undefined> {
  const recorded = async (binary: string) => Object.freeze({ digest: (await readHostGuestContractIdentityV1(dirname(binary)))?.digest ?? null });
  if (host !== undefined) {
    try { const binary = playgroundNativeHostArtifactV1(workspace, host, mode); return binary !== undefined && playgroundPhysicalKindV1(binary) === "file" ? await recorded(binary) : undefined; } catch { return undefined; }
  }
  const [{ withNativeRendererBinaryV1 }, { createIssuedResourceControlV1, PublishedArtifactAbsentV1 }] = await Promise.all([
    import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🦀️native/📜️script.ts"),
    import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
  ]);
  try {
    return await withNativeRendererBinaryV1(join(workspace, WGPU_RENDERER, "📦️packages/🦀️rust"), mode, workspace, invocation, createIssuedResourceControlV1(invocation, "playground:native-renderer-published", 0, invocation.control.signal), async path => recorded(path));
  } catch (error) {
    if (error instanceof PublishedArtifactAbsentV1) return undefined;
    throw error;
  }
}

/** 🎮️ Prepares and runs the publications required by the original playground request. */
export async function serveRootPlaygroundV1(workspace: string, invocation: ScriptInvocation, argv: readonly string[]): Promise<void> {
  const request = rootDevPlaygroundRequestV1(argv);
  if (!request) throw refuseDevV1("failed","playground.usage-dev-playground-variant-react-wgpu-native");
  const original = readOwnedBuildInvocationV1(workspace, invocation, argv);
  if (original.buildMode !== request.profile) throw refuseDevV1("invalid","playground.playground-profile-must-match-the-original-native");
  issueRepositoryScriptProvidersV1(process.env);
  const previousCatalog = process.env.SEMIO_PLUGIN_CATALOG;
  if (request.serveExisting && request.renderer === "native") {
    try { await serveExistingNativePlaygroundV1(workspace, invocation, request); }
    finally { if (previousCatalog === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = previousCatalog; }
    return;
  }
  try {
    if (request.serveExisting || request.rendererSourceCutDigest !== undefined) {
      const owner = await selectPlaygroundCatalogProviderV1(workspace, runtimeCatalogProjectionRootV1());
      const catalogRoot = join(workspace, owner.publication.outputRoot);
      if (publicationMissing(catalogRoot, [GENERATED_PLUGINS_PROJECTION, GENERATED_PLAYGROUNDS_PROJECTION, "📣️publication.json", "🦀️catalog.json"])) {
        throw refuseDevV1("failed","playground.serve-existing-requires-a-published-playground-catalog");
      }
      process.env.SEMIO_PLUGIN_CATALOG = catalogRoot;
      if (request.rendererSourceCutDigest !== undefined) return await serveRetainedWgpuRendererV1(workspace,invocation,argv,request.rendererSourceCutDigest,request.serveExisting===true);
      const bundle = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
      const lane = [request.variant, "react", request.profile];
      const outcome = await withContainedScriptInvocationV1(invocation, async current => {
        const { ActivationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts");
        const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts");
        await new ActivationScript(bundle, workspace, current).run(lane);
        await new ServeScript(bundle, workspace, current).runExisting(lane);
      });
      if (outcome.status === "failed") throw serveExistingHostActivationErrorV1(outcome.error);
      return;
    }
    if (request.renderer === "native") {
      const { preflightExistingRepositoryCompilerV1 } = await import("../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts");
      await preflightExistingRepositoryCompilerV1(workspace, invocation, createIssuedResourceControlV1(invocation, "playground:compiler-preflight", 0));
    }
    Object.assign(process.env, runSnapshotStepV1(process.env, process.pid));
    const stage = { invocation };
    const { playgroundPublicationPrerequisitesV1 } = await import("../📡️scan-feed/⚛️react/🟦️.ts");
    const { playgroundGeneratedScanPortsV1 } = await import("../📡️scan-feed/🟦️.ts");
    const publicationPrerequisites = await playgroundPublicationPrerequisitesV1(workspace, runtimeCatalogProjectionRootV1(), playgroundGeneratedScanPortsV1(workspace, invocation));
    await ensurePlaygroundGeneratedInputsV1(workspace, invocation, publicationPrerequisites);
    const projectCatalog = async () => String((await runPlaygroundStageV1(workspace, "catalog", {}, stage)).root);
    process.env.SEMIO_PLUGIN_CATALOG = await readmitPlaygroundClosureV1(workspace, await projectCatalog(), request.variant, "boot", { describe: ids => describeWorkspaceComponentsV1(workspace, invocation, createIssuedResourceControlV1(invocation, "playground:readmission", 0), ids), regenerate: projectCatalog });
    await advanceScriptInvocation(invocation, "playground:catalog-projection", "loading");
    await holdOwnedRunSourceV1(process.env, workspace);
    const { refreshed: sessionRefreshed } = await runPlaygroundStageV1(workspace, "session", { variant: request.variant, profile: request.profile }, stage);
    const configuredCatalog = runtimeCatalogProjectionRootV1();
    const { generated: scanned } = await runPlaygroundStageV1(workspace, "generated", { variant: request.variant, scan: request.renderer === "react" ? "react" : "all", ...configuredCatalog === undefined ? {} : { configured: configuredCatalog } }, stage);
    let generated = scanned;
    if (request.renderer === "react") {
      const contribution = loadDevContribution(workspace, resolvePlaygroundFilter(request.variant));
      if (contribution) {
        const { reactPlaygroundGeneratedWorkV1 } = await import("../📡️scan-feed/⚛️react/🟦️.ts");
        const work = await reactPlaygroundGeneratedWorkV1(workspace, contribution.browserEntry, scanned, invocation.control.signal);
        await ensurePlaygroundGeneratedInputsV1(workspace, invocation, work.immediate);
        generated = work.remaining;
      }
    }
    if (request.renderer === "native") {
      await prepareNativeRuntimeAssets(workspace);
      await runNativePlayground(workspace, invocation, request, generated, readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot);
      return;
    }
    const contribution = request.renderer === "react" ? loadDevContribution(workspace, resolvePlaygroundFilter(request.variant)) : undefined;
    const facet = frameworkOsEngineFacetV1(contribution?.browserSessionFactories ?? []);
    const products = repositoryCachePartitionRootDataV1(workspace, "products");
    const puzzle = request.renderer === "react" && request.variant === "s" && facet === "play" ? frameworkOsEngineDeliveriesV1(products, {version: 1, mode: request.profile, facet}).find(delivery => delivery.id === "puzzle") : undefined;
    if (request.renderer === "react" && request.variant === "s" && facet === "play" && !puzzle) throw refuseDevV1("invalid","playground.declared-puzzle-engine-required");
    const deferPuzzle = puzzle !== undefined && publicationMissing(puzzle.root, [".semio-artifact.json", ...puzzle.files]);
    if (request.renderer === "react" && !request.sourceCut) await preparePlaygroundBrowserWasmV1(workspace, invocation, request.variant, request.profile, facet);
    await runPlaygroundStageV1(workspace, "browser-support", { profile: request.profile }, stage);
    let wgpuRendererDigest: string | undefined;
    if (request.renderer === "wgpu") {
      await withScriptInvocationCapacityReadyV1(invocation,async()=>undefined);
      if (request.variant === "generation3d") await ensureWgpuBrowserInputsV1(workspace, invocation, generated);
      else wgpuRendererDigest = await ensureWgpuRenderer(workspace, invocation, argv, request.profile, generated);
    }
    const emitterPin = request.publishedEmitter === undefined ? undefined : descriptorEmitterPinArgumentsV1(request.publishedEmitter, request.profile, process.platform);
    const componentPassStrategy = request.renderer === "react" && request.profile === "prototype" ? "per-component" : "grouped";
    const { componentIds: bootComponentIds, restaged, sourceRoot: ownedSourceRoot } = await runPlaygroundStageV1(workspace, "boot-components", { variant: request.variant, profile: request.profile, generated, ...emitterPin === undefined ? {} : { emitterPin }, freshLane: request.freshLane === true, strategy: componentPassStrategy, ...request.sourceSnapshotDigest === undefined ? {} : { sourceSnapshotDigest: request.sourceSnapshotDigest } }, stage);
    if (ownedSourceRoot !== undefined) Object.assign(process.env, ownedSourceSnapshotEnvironmentV1(ownedSourceRoot));
    const componentIds: ReadonlySet<string> = new Set(bootComponentIds);
    await runPlaygroundStageV1(workspace, "playground-engines", { variant: request.variant }, stage);
    const activationRoot = join(developmentRuntimeRoot(workspace, request.variant, request.profile, request.renderer), "activation");
    const receipt = publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot);
    let activationRequired = restaged || sessionRefreshed || playgroundActivationRequiredV1(request.variant, request.profile, componentIds, receipt);
    if (!activationRequired && receipt) {
      const { activationComponentDigestV1, activationFilesDigest, activationReceiptArtifactsCurrentV1 } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts");
      const { artifactFiles } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts");
      const { withInfiniteFontArtifactV1 } = await import("../../../../../../💻️os/📦️packages/🟦️typescript/🔨️modules/♾️infinite/🔤️fonts/👓️reading/🟦️.ts");
      const modules = builtPluginModulesRootIn(workspace, request.profile), support = new Map<string, string>();
      for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) for (const [name, file] of artifactFiles(join(modules, directory))) support.set(join(directory, name), file);
      const control = createRequestedIssuedResourceControlV1(scriptCompilerAdmissionControlV1(invocation, "playground:activation-digest", 60000), 0, invocation.control.signal);
      activationRequired = !await withInfiniteFontArtifactV1(workspace, request.profile, invocation, control, async artifact => {
        support.set(FONT_ASSET, join(artifact.path, FONT_ASSET));
        const digest = await activationFilesDigest(support, control.signal);
        return activationReceiptArtifactsCurrentV1(receipt.plugins, digest, id => activationComponentDigestV1(join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories)), control.signal));
      });
    }
    if (request.renderer === "wgpu") {
      const required: Parameters<typeof serveWgpuPlayground>[6] = request.variant === "generation3d" ? {componentIds, generated, hostId: playgroundCatalog().find(row => row.variant === request.variant)?.pluginId ?? request.variant, freshLane: request.freshLane === true, strategy: componentPassStrategy, ...(emitterPin === undefined ? {} : {emitterPin})} : undefined;
      await serveWgpuPlayground(workspace, invocation, argv, request.variant, request.profile, activationRequired, required, wgpuRendererDigest);
      return;
    }
    await runRendererDeliveryStagesV1(rendererEngineDeliveriesV1(workspace, request.variant, request.profile), deferPuzzle, rendererEngineMissingV1, invocation.control.signal, delivery => runPlaygroundStageV1(workspace, "renderer-engine", { variant: request.variant, profile: request.profile, deferPuzzle, engine: delivery.id }, stage));
    const bundle = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
    const lane = [request.variant, request.renderer, request.profile];
    const hostId = playgroundCatalog().find(row => row.variant === request.variant)?.pluginId ?? request.variant;
    const required = request.variant === "flow" || request.variant === "sourcing" || request.variant === "generation3d" || request.variant === "cad" ? componentIds : undefined;
    const modules = builtPluginModulesRootIn(workspace, request.profile);
    const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
    const verdicts = () => [...componentIds].map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}));
    const pathFor = (id: string) => join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories));
    let activate = activationRequired, newerSourcesShown = false;
    const showNewerSources = (): void => {
      const newer = componentsWithNewerSourcesV1([...componentIds].map(id => [id, pathFor(id)] as const), workspace);
      if (newerSourcesShown || newer.length === 0) return;
      newerSourcesShown = true;
      sayDevV1("playground.newer-sources-available", { components: newer.join(", ") });
    };
    const attempt = async () => {
      showNewerSources();
      await withScriptInvocationCapacityReadyV1(invocation,async()=>undefined);
      const outcome = await withContainedScriptInvocationV1(invocation, async current => {
        if (required) {
          requireBootVerdictsV1(required, verdicts(), pathFor);
          if (!activate && playgroundActivationRequiredV1(request.variant, request.profile, required,
            publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot))) activate = true;
        }
        if (activate) {
          const { ActivationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts");
          const script = new ActivationScript(bundle, workspace, current);
          if (required) await script.runWithRequired(lane, required);
          else await script.run(lane);
        }
        if (required && playgroundActivationRequiredV1(request.variant, request.profile, required,
          publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot))) throw refuseDevV1("invalid","playground.activation-receipt-omits-required-boot-components");
        const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts");
        if (deferPuzzle) {
          const {withLazyPuzzleProducerV1} = await import("./🕸️lazy/🏭️puzzle/🟦️.ts");
          await withLazyPuzzleProducerV1(workspace, current, channel => new ServeScript(bundle, workspace, current).runWithLazyPuzzle(lane, channel));
        } else await new ServeScript(bundle, workspace, current).run(lane);
      });
      if (outcome.status === "failed") throw outcome.error;
    };
    const runModelPasses = (passes: readonly Readonly<{ selected: ReadonlySet<string>; freshLane: boolean }>[]) => runPlaygroundStageV1(workspace, "model-passes", { profile: request.profile, facet: "browser", generated, ...emitterPin === undefined ? {} : { emitterPin }, passes: passes.map(pass => ({ selected: [...pass.selected], freshLane: pass.freshLane })) }, stage);
    const refresh = async () => {
      if (required) {
        const rows = verdicts(), decision = requiredBootDecisionV1(required, rows);
        if (decision.action === "refuse") requireBootVerdictsV1(required, rows, pathFor);
        const selected = new Set(decision.stale);
        await runModelPasses(playgroundComponentPassesV1(hostId, selected, request.freshLane === true && selected.has(hostId), componentPassStrategy));
      } else await runModelPasses([{ selected: new Set([hostId]), freshLane: request.freshLane === true }]);
      activate = true;
    };
    if (required) await retryRequiredActivationV1(required, attempt, refresh, {signal: invocation.control.signal});
    else await retryHostActivationV1(hostId, attempt, refresh, {signal: invocation.control.signal});
  } finally {
    if (previousCatalog === undefined) delete process.env.SEMIO_PLUGIN_CATALOG;
    else process.env.SEMIO_PLUGIN_CATALOG = previousCatalog;
  }
}
