import {ensureInfiniteFontPublicationV1} from "../../../../../../💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts";
import { lstatSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { BundleScript, createRequestedIssuedResourceControlV1, withContainedScriptInvocationV1, type ScriptCommand, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { advanceScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { requireOwnedPlaygroundSourceCutControlV1, requireReceivedPlaygroundCutControlV1, requireReceivedPlaygroundExecutionRootV1, type PlaygroundSourceCutV1 } from "../📸️cut/🟦️.ts";
import { readOwnedBuildInvocationV1 } from "../../../🏗️build/📥️caller/🟦️.ts";
import { readBuildOwnerRegistryV1 } from "../../../🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../🏃️process/🔌️providers/🟦️.ts";
import { loadCatalogBuildProvidersV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts";
import { DESCRIPTOR_EMITTER_MANIFEST_V1, descriptorEmitterBinaryNameV1, descriptorEmitterPinArgumentsV1, descriptorEmitterRequestV1, type DescriptorEmitterPinV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { GENERATED_PLAYGROUNDS_PROJECTION, GENERATED_PLUGINS_PROJECTION, runtimeCatalogBuildInventoryV1, readGeneratedCatalogProjection, runtimeCatalogProjectionRootV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, builtPluginModulesRootIn, developmentRuntimeRoot, playgroundSessionsRootV1, preparedComponentVerdict, readActivationReceipt, type PreparedComponentFacts } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { frameworkOsEngineBindingsV1, frameworkOsEngineDeliveriesV1, frameworkOsEngineFacetV1, frameworkOsEngineSourceOwnersV1 } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { engineWasmProducerScriptV1, missingEngineBindingsV1, missingFilesV1, undeclaredEngineProducerV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🟦️.ts";
import { loadDevContribution } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { retryHostActivationV1, retryRequiredActivationV1, requireBootVerdictsV1, requiredBootDecisionV1 } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts";
import { playgroundCatalog, resolvePlaygroundFilter } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🏗️build/📋️plan/🟦️.ts";
import { MODULE_SHARD_DIRECTORY, moduleDirectoryName } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { SHARD_WORKER_FILE } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts";
import { shardWorkerPublicationV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts";
import { fontAssetPublicationRootV1 } from "../../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/📦️publication/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { rootDevPlaygroundRequestV1 } from "../🌱️birth/📨️playground-request/🟦️.ts";
import { playgroundActivationRequiredV1, playgroundComponentPassesV1, runPlaygroundComponentPassesV1 } from "./🧮️passes/🟦️.ts";
import { nativeHostFilesystemViewV1, nativeHostTaskV1, playgroundNativeHostArtifactV1 } from "../../../🎮️playground/🖥️native-host/🟦️.ts";
import { createNativeHostSourceEditReceiverV1 } from "../../../🎮️playground/🖥️native-host/🔁️churn/🟦️.ts";
import { issueStoreReceiptV1, settleStoreReceiptV1 } from "../../../🏗️build/🧾️store-receipt/🟨️.mjs";
import { judgeNativeServeExistingPairV1, planNativeServeExistingV1, requireNativeServeExistingV1, type NativeServeExistingFactsV1 } from "./🚀️serve-existing/🟦️.ts";
import { HOST_GUEST_CONTRACT_RECORD_FILE, encodeHostGuestContractIdentityV1, hostGuestContractIdentityV1, readHostGuestContractIdentityV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import { nativeCallerPhaseV1, readNativeCallerAuthorityV1 } from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { runOwnedCommand } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";

function physicalKind(path: string): "directory" | "file" | "other" | null {
  try {
    const stat = lstatSync(path);
    return stat.isFile() ? "file" : stat.isDirectory() ? "directory" : "other";
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}

function publicationMissing(root: string, files: readonly string[]): boolean {
  const kinds = files.map(file => physicalKind(join(root, file)));
  if (kinds.some(kind => kind !== null && kind !== "file")) throw Error("Expected a physical playground publication file");
  return kinds.includes(null);
}

async function selectPlaygroundCatalogProviderV1(workspace: string, configured: string | undefined) {
  if (configured !== undefined && (!configured || configured.includes("\0"))) throw Error("Explicit catalog root required");
  const selected = configured === undefined ? undefined : resolve(configured);
  const readText = (path: string) => readFileSync(join(workspace, path), "utf8");
  const owners = readBuildOwnerRegistryV1(JSON.parse(readText("📋️build-owners.json")));
  const providers = await loadCatalogBuildProvidersV1(owners.catalogProviders.map(({ ownerRoot, sourcePath }) => ({ ownerRoot, sourcePath })), {
    readText,
    kind: path => physicalKind(join(workspace, path)),
    load: path => import(pathToFileURL(join(workspace, path)).href),
  });
  const matches = providers.filter(owner => selected === undefined || join(workspace, owner.publication.outputRoot) === selected);
  if (matches.length !== 1) throw Error("Select one declared playground catalog publication through SEMIO_PLUGIN_CATALOG");
  return matches[0]!;
}

const PLAYGROUND_FONT_TOOL_V1 = "🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust";
const PLAYGROUND_NATIVE_TRANSPILE_V1 = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile";

/** 🏭️ Resolves missing generator requests within the React boot producers before or after catalog publication. */
export async function reactPlaygroundGeneratedArgumentsV1(
  workspace: string,
  variant: string,
  configured: string | undefined,
  control: import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts").GeneratedScanControlV1,
): Promise<readonly (readonly string[])[]> {
  const { publication } = await selectPlaygroundCatalogProviderV1(workspace, configured);
  const { publicationIncludesPackageV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🟦️.ts");
  const { TAXONOMY, generatePluginRegistryReport } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  const { projectPlaygroundRegistryV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts");
  const { discoverCatalogPackages, registryCatalogInputView } = await import("../../../📦️packages/🟦️typescript/📇️inventory/🟦️.ts");
  const { runtimeComponentClosure } = await import("../../../🕸️dependencies/🧩️runtime/🟨️.mjs");
  const { manifestClosureV1 } = await import("../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts");
  const { generatedPrerequisiteArgumentsV1 } = await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts");
  control.signal?.throwIfAborted();
  const view = registryCatalogInputView(workspace, TAXONOMY);
  const packages = discoverCatalogPackages(workspace, TAXONOMY, view).filter(pkg => publicationIncludesPackageV1(publication, pkg.manifestPath));
  const options = { packages, view, staleChannel: "exclude" as const };
  const { entries } = generatePluginRegistryReport(workspace, options);
  const rows = projectPlaygroundRegistryV1(workspace, entries, view).filter(row => row.variant === variant);
  if (rows.length > 1) throw Error(`Duplicate declared React playground variant: ${variant}`);
  const row = rows[0];
  if (row === undefined) return [];
  const selected = new Set(runtimeComponentClosure(entries, [{ id: row.pluginId, appScoped: true }]));
  const contribution = loadDevContribution(workspace, row);
  const facet = frameworkOsEngineFacetV1(contribution?.browserSessionFactories ?? []);
  const roots = [
    ...entries.filter(entry => selected.has(entry.pluginId)).map(entry => entry.cratePath),
    ...frameworkOsEngineSourceOwnersV1(facet),
    ...row.engines.flatMap(engine => {
      const owner = frameworkOsEngineBindingsV1(relative(workspace, resolve(workspace, engine)))?.sourceOwner;
      return owner === undefined ? [] : [owner];
    }),
    PLAYGROUND_FONT_TOOL_V1, PLAYGROUND_NATIVE_TRANSPILE_V1, dirname(DESCRIPTOR_EMITTER_MANIFEST_V1),
  ].map(root => root.split(sep).join("/"));
  const closure = manifestClosureV1(workspace, roots, { scope: "package", tests: false });
  if (closure.unsupported.length > 0) throw Error(`Unsupported React playground Cargo inputs: ${closure.unsupported.join(", ")}`);
  const crates = new Set(closure.crates.map(crate => crate.directory));
  const targets = new Set(Object.values(TAXONOMY.generatorContracts).flatMap(contract =>
    contract.ownership === "owned" && contract.target && contract.nativeConsumers?.some(consumer => crates.has(consumer)) ? [contract.target] : [],
  ));
  return generatedPrerequisiteArgumentsV1(workspace, control, targets);
}

/** 🗂️ Locates the declared publication in an already retained playground source. */
export async function retainedPlaygroundCatalogRootV1(sourceRoot:string):Promise<string>{
 const owner=await selectPlaygroundCatalogProviderV1(sourceRoot,undefined);
 return join(sourceRoot,owner.publication.outputRoot);
}

export async function ensurePlaygroundCatalogV1(workspace: string, invocation: ScriptInvocation): Promise<string> {
  const files = [GENERATED_PLUGINS_PROJECTION, GENERATED_PLAYGROUNDS_PROJECTION, "📣️publication.json", "🦀️catalog.json"];
  const owner = await selectPlaygroundCatalogProviderV1(workspace, runtimeCatalogProjectionRootV1());
  const root = join(workspace, owner.publication.outputRoot);
  const { GenerateScript } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts");
  const { catalogReceiptCurrentV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts");
  const { registryCatalogInputView } = await import("../../../📦️packages/🟦️typescript/📇️inventory/🟦️.ts");
  const { TAXONOMY } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  if (publicationMissing(root, files) || !catalogReceiptCurrentV1(workspace, root, registryCatalogInputView(workspace, TAXONOMY))) {
    await new GenerateScript(join(workspace, owner.projectRoot), workspace, invocation, owner.publication).run([]);
  }
  return root;
}

async function ensureBrowserSupport(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release"): Promise<void> {
  const moduleRoot = builtPluginModulesRootIn(workspace, mode);
  if (publicationMissing(moduleRoot, [join(PREVIEW2_VENDOR_RELATIVE, ".semio-artifact.json"), join(MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE)]) || shardWorkerPublicationV1(readFileSync(join(moduleRoot, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE), "utf8")) !== "current") {
    const { SupportScript } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts");
    const support = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript");
    await new SupportScript(support, workspace, invocation).run([]);
  }
  await ensureInfiniteFontPublicationV1(workspace, invocation, mode);
}

async function ensureRendererEngines(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", deferPuzzle = false): Promise<void> {
  const contribution = loadDevContribution(workspace, resolvePlaygroundFilter(variant));
  const facet = frameworkOsEngineFacetV1(contribution?.browserSessionFactories ?? []);
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  for (const delivery of frameworkOsEngineDeliveriesV1(products, { version: 1, mode, facet })) {
    if (deferPuzzle && delivery.id === "puzzle") continue;
    if (!publicationMissing(delivery.root, [".semio-artifact.json", ...delivery.files])) continue;
    const owner = join(workspace, delivery.sourceOwner);
    const { WasmScript }: { WasmScript?: unknown } = await import(pathToFileURL(join(owner, "📜️script.ts")).href);
    if (typeof WasmScript !== "function" || !(WasmScript.prototype instanceof BundleScript)) {
      throw Error(`Declared browser engine requires an owned wasm producer for ${delivery.packageName}`);
    }
    const Producer = WasmScript as ScriptCommand;
    await new Producer(owner, workspace, invocation).run([]);
  }
}

/** 🕸️ Produces the wasm bindings of every engine the playground row declares beside its sources, through the engine's own `wasm` producer script, and refuses with the engine's `wasm` target named when they stay absent.
 * @see ../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🟦️.ts */
async function ensurePlaygroundEngines(workspace: string, invocation: ScriptInvocation, variant: string): Promise<void> {
  const playground = playgroundCatalog().find(row => row.variant === variant);
  if (!playground) throw Error(`Missing generated playground ${variant}`);
  for (const engine of playground.engines) {
    const bindings = frameworkOsEngineBindingsV1(relative(workspace, resolve(workspace, engine)));
    if (bindings === undefined) continue;
    const root = bindings.sourceOwner;
    const absent = () => missingFilesV1(join(workspace, bindings.directory), bindings.files, path => physicalKind(path) === "file");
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

async function preparePlaygroundModels(workspace: string, invocation: ScriptInvocation, missing: ReadonlySet<string>, mode: "prototype" | "release", facet: "browser" | "model", generated: readonly (readonly string[])[], emitterPin?: DescriptorEmitterPinV1, freshLane = false): Promise<void> {
  if (missing.size === 0) return;
  await ensurePlaygroundGeneratedInputsV1(workspace, invocation, generated);
  const { buildComponentClosureV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
  if (facet === "browser") {
    const { ensureNativeTranspileV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts");
    await ensureNativeTranspileV1(workspace, invocation, scriptCompilerAdmissionControlV1(invocation, "playground:native-transpile", 0));
  }
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  if (emitterPin === undefined && playgroundDescriptorEmitterMissingV1(products, mode, process.platform)) {
    const { buildDescriptorEmitterV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts");
    await buildDescriptorEmitterV1(workspace, invocation,
      scriptCompilerAdmissionControlV1(invocation, "playground:descriptor-emitter", 0));
  }
  const { repositoryCargoNetworkV1 } = await import("../../../📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
  const control = scriptCompilerAdmissionControlV1(invocation, "playground:components", 0);
  await buildComponentClosureV1(workspace, missing, {
    facet, invocation, ...(emitterPin === undefined ? {} : { emitterPin }), ...(freshLane ? { freshLane: true } : {}),
    network: repositoryCargoNetworkV1(invocation, workspace),
    control,
  });
}

/** 📦️ Builds missing browser boot components through their managed driver using the original launch. */
async function ensureBootComponents(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", generated: readonly (readonly string[])[], emitterPin?: DescriptorEmitterPinV1, freshLane = false, strategy: "grouped" | "per-component" = "grouped"): Promise<Readonly<{ componentIds: ReadonlySet<string>; restaged: boolean }>> {
  const { playgroundComponentClosureV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
  const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
  const modules = builtPluginModulesRootIn(workspace, mode);
  const boot = playgroundComponentClosureV1(variant, "boot");
  const selected = new Set(emitterPin === undefined ? missingPlaygroundBootComponentsV1(boot, id => stagedComponentFacts(modules, id)) : boot);
  const host = freshLane || strategy === "per-component" ? playgroundCatalog().find(row => row.variant === variant)?.pluginId : "";
  if ((freshLane || strategy === "per-component") && !host) throw Error(`Missing playground host component: ${variant}`);
  const passes = playgroundComponentPassesV1(host ?? "", selected, freshLane, strategy);
  if (passes.length) await ensurePlaygroundGeneratedInputsV1(workspace, invocation, generated);
  await runPlaygroundComponentPassesV1(passes, emitterPin !== undefined,
    ids => new Set([...ids].filter(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}).kind !== "prepared")),
    (ids, fresh) => preparePlaygroundModels(workspace, invocation, ids, mode, "browser", [], emitterPin, fresh));
  return { componentIds: boot, restaged: passes.length > 0 };
}

import {WGPU_RENDERER} from "./🧊️wgpu/📋️selection/🟦️.ts";
export {preparedWgpuCargoSelectionV1} from "./🧊️wgpu/📋️selection/🟦️.ts";

type VerifiedWgpuRendererV1=Readonly<{directory:string;files:readonly Readonly<{path:string;sha256:string}>[]}>;

async function verifiedWgpuRendererWasmV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", outputDirectory: string, prepared?: Readonly<{cut:PlaygroundSourceCutV1;control:ResourceLeaseControl}>): Promise<VerifiedWgpuRendererV1|undefined> {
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
  return withRepositoryCompilerStoreV1(workspace, mode, prepared?.control??createIssuedResourceControlV1(invocation, "playground:wgpu-witness", 0), scriptInvocationEnvironment(invocation, process.env), async (compiler, phaseControl) => verifyWgpuCompilerStoreV1(compiler.storage, async () => {
    const environment = compiler.environment, directories = cargoDirectories(workspace, environment);
    const control = cargoProvenancePhysicalControlV1({ cancelled: () => phaseControl.signal.aborted, deadlineMs: 86_400_000, remainingMs: () => phaseControl.remainingMilliseconds(), onProgress: () => {} });
    const physical = new CurrentPhysicalOwnerV1(workspace, control), cacheRoot = unitCacheRootV1(compiler.root);
    const compilerContext={buildDirectory:directories.build,buildOwned:(directory:string)=>laneBuildDirectoryOwnedV1(cacheRoot,directory),cargoHome:resolve(environment.CARGO_HOME!),fixtureCollections};
    const compilerCurrent = (observation: Parameters<typeof runtimeCargoObservationCurrentV1>[0], current: Parameters<typeof runtimeCargoObservationCurrentV1>[1]["physical"], verifiedRoot?:string) => runtimeCargoObservationCurrentV1(observation, { ...compilerContext, root: verifiedRoot??workspace, cwd: observation.cwd, outDirectory: "", physical: current });
    const workspaceManifest=resolve(workspace,cargoWorkspaceForManifest(sourceRoot,relative(workspace,manifest).replaceAll("\\","/")).manifest);
    const current = await findCurrentLaneWasmV1(cacheRoot, (receipt: Parameters<typeof runtimeWasmObservationCurrentV1>[0]) => runtimeWasmObservationCurrentV1(receipt, { root: workspace, codeRoot, profile: mode, manifest, workspaceManifest, outputDirectory, owner, physical, compilerCurrent,...prepared?{sourceCut:{kind:"owned" as const,invocation,cut:prepared.cut,control:phaseControl,compiler:compilerContext}}:{} }));
    if(!current)return;
    return Object.freeze({directory:current.receipt.outputDirectory,files:Object.freeze(current.receipt.outputs.map(file=>Object.freeze({path:file.path,sha256:file.sha256})))});
  }));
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
    const kind = physicalKind(path);
    if (kind === null) return undefined;
    if (kind !== "file") throw Error("Expected a physical playground publication file");
    return readFileSync(path, "utf8");
  }, async () => {
    const { createUiNativeRouter } = await import("../../../../../../../🔨️modules/🖱️ui/📦️packages/🦀️rust/📜️script.ts");
    await createUiNativeRouter(join(workspace, "🧰️framework/🔨️modules/🖱️ui/📦️packages/🦀️rust"), workspace).run(["generate"], invocation);
  });
}

async function ensureWgpuRenderer(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", generated: readonly (readonly string[])[]): Promise<void> {
  await ensureWgpuBrowserInputsV1(workspace,invocation,generated);
  const renderer=join(workspace,WGPU_RENDERER),rustOwner=join(renderer,"📦️packages/🦀️rust");
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  const { frameworkOsViteArtifactPathsV1 } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts");
  const publication = frameworkOsViteArtifactPathsV1(products, mode).renderer;
  const { ensureWgpuRendererPublicationV1 } = await import("./🧊️wgpu/🟦️.ts");
  await ensureWgpuRendererPublicationV1(
    () => currentWgpuRendererWasmV1(workspace, invocation, mode, publication.directory),
    async () => {
      const { buildWasmRenderer } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📜️script.ts");
      const control = scriptCompilerAdmissionControlV1(invocation, "playground:wgpu-wasm", 0);
      await buildWasmRenderer({ rustPackageRoot: rustOwner, componentRoot: join(renderer, "🧩️component/📦️packages/🦀️rust"), workspace, profile: mode, invocation, control });
    },
  );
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
    await new BuildScript(rustOwner,workspace,invocation).runWithPreparedSourceCutV1(mode,cut,control,freshLane);
  };
  await ensureWgpuRendererPublicationV1(
    async()=>{verified=await verifiedWgpuRendererWasmV1(workspace,invocation,mode,publication.directory,{cut,control});return verified!==undefined;},
    ()=>build(false),
    ()=>build(true),
  );
  requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control);
  if(!verified)throw Error("Actual verified renderer publication required");
  return verified;
}

/** 🔍️ Refuses a live WGPU start when current boot bytes do not match its activation receipt. */
export async function verifyLiveWgpuActivationV1(workspace:string,invocation:ScriptInvocation,variant:string,mode:"prototype"|"release",required:ReadonlySet<string>):Promise<void>{
  if(variant!=="generation3d"||!required.size)throw Error("Exact Generation3D boot selection required");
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
    if (rows.length !== 1 || !rows[0]!.directoryName) throw Error(`Exact WGPU boot catalog entry required: ${id}`);
    return rows[0]!;
  });
  const policy = artifactsStorageSchema.definitions.Protocol.const;
  const request = (path: string, owner: string) => ({version: 1 as const, path, owner, maximumBytes: policy.maximumOutputBytes, maximumFiles: policy.maximumFiles});
  const products = repositoryCachePartitionRootDataV1(workspace, "products"), fontPath = fontAssetPublicationRootV1(products, mode);
  const font = frameworkOsViteArtifactInputsV1(products, {version: 1, mode, renderer: "wgpu", command: "serve", engines: "none"}).find(row => row.path === fontPath);
  if (!font) throw Error("Declared WGPU font artifact required");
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
    if (playgroundActivationRequiredV1(variant, mode, required, receipt)) throw Error("WGPU activation receipt omits required boot components");
    const member = (path: string) => {
      const found = group.artifacts.find(row => row.path === path);
      if (!found) throw Error("Exact WGPU activation artifact required");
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
      if (!activated || activated.artifactSha256 !== expected) throw Error(`WGPU activation artifact differs: ${row.pluginId}`);
      if (row.role !== "extension") continue;
      const installed = member(join(runtime, "extensions", row.directoryName!));
      const expectedFiles = [...component.files, EXTENSION_INSTALL_META].sort();
      if (JSON.stringify([...installed.files].sort()) !== JSON.stringify(expectedFiles)) throw Error(`WGPU extension roster differs: ${row.pluginId}`);
      const metadataBytes = await readArtifactBytesV1(join(installed.path, EXTENSION_INSTALL_META), policy.maximumManifestBytes, group.control.signal);
      const metadata = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(metadataBytes));
      const identity = {...activated, directoryName: row.directoryName!, moduleUrl: `${MODULE_EXTENSION_ROUTE}/${row.directoryName}/${MODULE_BRIDGE_FILE}`};
      if (!matchesInstalledExtensionV1(metadata, identity, installed.files.includes(MODULE_BRIDGE_FILE)) || !await installedExtensionBytesMatchV1(component.path, installed.path, group.control.signal)) throw Error(`WGPU extension installation differs: ${row.pluginId}`);
    }
    await group.recheck();
    if (JSON.stringify(readActivationReceipt(receiptRoot)) !== saved) throw Error("WGPU activation receipt changed during verification");
  })));
}

async function serveWgpuPlayground(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", restaged: boolean, required?: Readonly<{componentIds: ReadonlySet<string>; generated: readonly (readonly string[])[]; hostId: string; freshLane: boolean; strategy: "grouped" | "per-component"; emitterPin?: DescriptorEmitterPinV1}>): Promise<void> {
  const playground = playgroundCatalog().find(row => row.variant === variant);
  if (!playground) throw Error(`Missing generated playground ${variant}`);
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
      await ensureWgpuRenderer(workspace, invocation, mode, required.generated);
      const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
      const modules = builtPluginModulesRootIn(workspace, mode);
      const verdicts = [...required.componentIds].map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}));
      requireBootVerdictsV1(required.componentIds, verdicts, id => join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories)));
      if (playgroundActivationRequiredV1(variant, mode, required.componentIds, publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot))) throw Error("Activation receipt omits required boot components");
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
      for (const pass of playgroundComponentPassesV1(required.hostId, selected, required.freshLane && selected.has(required.hostId), required.strategy))
        await preparePlaygroundModels(workspace, invocation, pass.selected, mode, "browser", required.generated, required.emitterPin, pass.freshLane);
      activate = true;
    };
    await retryRequiredActivationV1(required.componentIds, attempt, refresh, {signal: invocation.control.signal});
  } else await attempt();
  const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts");
  const args = [variant, mode, "--port", String(playground.ports.wgpu)];
  if (playground.compositionConfigPath !== undefined) args.push("--composition", playground.compositionConfigPath);
  await new ServeScript(join(workspace, WGPU_RENDERER, "🌐️server"), workspace, invocation).run(args);
}

/** 🎮️ Serves only the already-activated source cut received from the parent. */
export async function serveReceivedWgpuPlaygroundV1(workspace:string,invocation:ScriptInvocation,variant:string,mode:"prototype"|"release",cut:PlaygroundSourceCutV1,control:ResourceLeaseControl):Promise<void>{
  requireReceivedPlaygroundCutControlV1(invocation,cut,control);
  const playground=playgroundCatalog().find(row=>row.variant===variant);
  if(!playground)throw Error(`Missing generated playground ${variant}`);
  const args=[variant,mode,"--port",String(playground.ports.wgpu)];
  if(playground.compositionConfigPath!==undefined)args.push("--composition",playground.compositionConfigPath);
  const root=requireReceivedPlaygroundExecutionRootV1(invocation,cut);
  const {ServeScript}=await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts");
  await new ServeScript(join(root,WGPU_RENDERER,"🌐️server"),workspace,invocation).runWithPreparedCutV1(args,cut,control);
}

async function buildPlaygroundNativeHost(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", host: unknown): Promise<void> {
  const { repositoryCargoNetworkV1 } = await import("../../../📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
  if (host === undefined) {
    const { buildNativeRenderer } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🦀️native/📜️script.ts");
    const rust = join(workspace, WGPU_RENDERER, "📦️packages/🦀️rust");
    await buildNativeRenderer(rust, mode, workspace, scriptCompilerAdmissionControlV1(invocation, "playground:native-renderer", 0), repositoryCargoNetworkV1(invocation, workspace), invocation);
    return;
  }
  const recipe = nativeHostTaskV1(host, mode, nativeHostFilesystemViewV1(workspace));
  const sourceRoot = readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot, identity = await hostGuestContractIdentityV1(sourceRoot, invocation.control.signal);
  const declaration = { workspaceRoot: workspace, projectRoot: recipe.host.cratePath, target: recipe.host.target, outputs: recipe.outputs };
  const issued = issueStoreReceiptV1(declaration), startedAtMs = Date.now();
  const label = "playground:native-host";
  const phase = nativeCallerPhaseV1(invocation, workspace, scriptCompilerAdmissionControlV1(invocation, label, 0));
  const sourceEdit = createNativeHostSourceEditReceiverV1(workspace);
  const environment = { ...process.env, ...issued, ...sourceEdit.environment, SEMIO_WORKSPACE_ROOT: workspace, SEMIO_BUILD_MODE: mode, SEMIO_TASK_PROJECT: recipe.host.project, SEMIO_TASK_TARGET: recipe.host.target };
  try {
    await phase.advance(label);
    await runOwnedCommand(process.execPath, [join(workspace, recipe.script), ...recipe.arguments], join(workspace, recipe.host.cratePath), label, 0, { ...phase.options(environment), deadline: phase.leaseControl, onLine: sourceEdit.observe });
    phase.budget();
    if ((await hostGuestContractIdentityV1(sourceRoot, invocation.control.signal)).digest !== identity.digest) throw Error("Host-guest contract sources changed during the native host build");
    await settleStoreReceiptV1(declaration, issued, { succeeded: true, startedAtMs });
    const binary = playgroundNativeHostArtifactV1(workspace, host, mode);
    if (binary === undefined) throw Error("Native host artifact absent after its build");
    writeFileSync(join(dirname(binary), HOST_GUEST_CONTRACT_RECORD_FILE), encodeHostGuestContractIdentityV1(identity));
  } catch (error) {
    await settleStoreReceiptV1(declaration, issued, { succeeded: false, startedAtMs }).catch(secondary => {
      throw new AggregateError([error, secondary], "Native host build and receipt retirement failed");
    });
    if (!phase.leaseControl.signal.aborted) throw sourceEdit.restore(error) ?? error;
    throw error;
  }
}

async function prepareNativeRuntimeAssets(workspace: string, invocation: ScriptInvocation): Promise<void> {
  const { RUNTIME_ASSET_CHANNELS } = await import("../../../../../../../🔨️modules/🖼️canvas/🔌️runtime-assets/🟦️.ts");
  for (const { id, directory, files } of RUNTIME_ASSET_CHANNELS) {
    const path = join(workspace, directory);
    if (!publicationMissing(path, files)) continue;
    if (id === "icon-pack") {
      const { runGenerateCatalogScript } = await import("../../../../../../../🔨️modules/🖼️assets/🧪️tests/🔬️typescript-package-commands/🟦️.ts");
      const root = join(workspace, "🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript");
      runGenerateCatalogScript({ root, repoRoot: workspace, invocation }, ["rust"]);
    }
    if (publicationMissing(path, files)) throw Error(`Missing native runtime assets in ${directory}`);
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

async function runNativePlayground(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", generated: readonly (readonly string[])[], freshLane = false, sourceRoot = workspace): Promise<void> {
  const { withPlaygroundSessionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  const { missing, host } = await withPlaygroundSessionV1(workspace, invocation, variant, async (session, projection) => {
    const row = projection.playgrounds.find(playground => playground.variant === variant);
    if (!row) throw Error(`Missing native playground ${variant}`);
    const missing = new Set<string>();
    for (const { pluginId } of session.plugins) {
      const entry = projection.entries.find(candidate => candidate.pluginId === pluginId);
      if (!entry) throw Error(`Missing Native component declaration: ${pluginId}`);
      if (await retainedNativeModelStateV1(products, mode, entry, sourceRoot) !== "current") missing.add(pluginId);
    }
    return { missing, host: row.nativeHost };
  });
  const target = freshLane ? playgroundCatalog().find(row => row.variant === variant)?.pluginId : "";
  if (freshLane && !target) throw Error(`Missing playground host component: ${variant}`);
  for (const pass of playgroundComponentPassesV1(target ?? "", missing, freshLane)) {
    await preparePlaygroundModels(workspace, invocation, pass.selected, mode, "model", generated, undefined, pass.freshLane);
  }
  const { publishNativePlaygroundRuntimeV1 } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🟦️.ts");
  await publishNativePlaygroundRuntimeV1(workspace, invocation, variant, invocation.control.signal);
  await buildPlaygroundNativeHost(workspace, invocation, mode, host);
  const { runRunScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts");
  await runRunScript({ root: join(workspace, WGPU_RENDERER, "⌨️native-entrypoint"), repoRoot: workspace, invocation }, [variant, mode]);
}

/** 🚀️ Launches the last published native model and renderer without any build, or refuses with a typed message; stale evidence follows the build route's SEMIO_DEV_STALE_COMPONENT_POLICY.
 * @see ../🎮️playground/🚀️serve-existing/🧬️schema/🔣️.json */
async function serveExistingNativePlaygroundV1(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release"): Promise<void> {
  const { staleComponentPolicyV1 } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts");
  const { withPlaygroundSessionV1, retainedPlaygroundSessionProjectionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
  const { catalogReceiptCurrentV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts");
  const { registryCatalogInputView } = await import("../../../📦️packages/🟦️typescript/📇️inventory/🟦️.ts");
  const { TAXONOMY } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  const policy = staleComponentPolicyV1(process.env), sourceRoot = readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot;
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
    if (!row) throw Error(`Missing native playground ${variant}`);
    facts.models = await Promise.all(session.plugins.map(async ({ pluginId }) => {
      const entry = projection.entries.find(candidate => candidate.pluginId === pluginId);
      if (!entry) throw Error(`Missing Native component declaration: ${pluginId}`);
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
  for (const warning of refuse()) console.warn(`--serve-existing serves stale ${warning} by SEMIO_DEV_STALE_COMPONENT_POLICY=serve`);
  const { publishNativePlaygroundRuntimeV1 } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🟦️.ts");
  await publishNativePlaygroundRuntimeV1(workspace, invocation, variant, invocation.control.signal);
  const { runRunScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts");
  await runRunScript({ root: join(workspace, WGPU_RENDERER, "⌨️native-entrypoint"), repoRoot: workspace, invocation }, [variant, mode]);
}

async function nativeRendererContractIdentityV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", host: unknown): Promise<Readonly<{ digest: string | null }> | undefined> {
  const recorded = async (binary: string) => Object.freeze({ digest: (await readHostGuestContractIdentityV1(dirname(binary)))?.digest ?? null });
  if (host !== undefined) {
    try { const binary = playgroundNativeHostArtifactV1(workspace, host, mode); return binary !== undefined && physicalKind(binary) === "file" ? await recorded(binary) : undefined; } catch { return undefined; }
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
  if (!request) throw Error("usage: dev playground <variant> <react|wgpu|native> <prototype|release> [--published-emitter <binary:receipt:index> for React prototype] [--fresh-lane] [--serve-existing for React or native]");
  const original = readOwnedBuildInvocationV1(workspace, invocation, argv);
  if (original.buildMode !== request.profile) throw Error("Playground profile must match the original native request");
  issueRepositoryScriptProvidersV1(process.env);
  const previousCatalog = process.env.SEMIO_PLUGIN_CATALOG;
  if (request.serveExisting && request.renderer === "native") {
    try { await serveExistingNativePlaygroundV1(workspace, invocation, request.variant, request.profile); }
    finally { if (previousCatalog === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = previousCatalog; }
    return;
  }
  try {
    if (request.serveExisting) {
      const owner = await selectPlaygroundCatalogProviderV1(workspace, runtimeCatalogProjectionRootV1());
      const catalogRoot = join(workspace, owner.publication.outputRoot);
      if (publicationMissing(catalogRoot, [GENERATED_PLUGINS_PROJECTION, GENERATED_PLAYGROUNDS_PROJECTION, "📣️publication.json", "🦀️catalog.json"])) {
        throw Error("--serve-existing requires a published playground catalog");
      }
      process.env.SEMIO_PLUGIN_CATALOG = catalogRoot;
      const bundle = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
      const lane = [request.variant, "react", request.profile];
      const outcome = await withContainedScriptInvocationV1(invocation, async current => {
        const { ActivationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts");
        const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts");
        await new ActivationScript(bundle, workspace, current).run(lane);
        await new ServeScript(bundle, workspace, current).runExisting(lane);
      });
      if (outcome.status === "failed") throw outcome.error;
      return;
    }
    process.env.SEMIO_PLUGIN_CATALOG = await ensurePlaygroundCatalogV1(workspace, invocation);
    const sessionRoot = join(playgroundSessionsRootV1(workspace, request.profile), request.variant);
    await advanceScriptInvocation(invocation, "playground:catalog-projection", "loading");
    const { refreshPlaygroundSessionPublicationV1, stagePlaygroundSession } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts");
    const projection = readGeneratedCatalogProjection();
    if (!projection.playgrounds.some(row => row.variant === request.variant)) throw Error(`Selected playground requires current compiled descriptors: ${request.variant}`);
    const sessionRefreshed = await refreshPlaygroundSessionPublicationV1(projection, async () => {
      await advanceScriptInvocation(invocation, "playground:session-validation", "loading");
      if (publicationMissing(sessionRoot, [".semio-artifact.json"])) return undefined;
      const { retainedPlaygroundSessionProjectionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
      return retainedPlaygroundSessionProjectionV1(workspace, invocation, request.variant);
    }, async current => {
      await advanceScriptInvocation(invocation, "playground:session-staging", "running");
      const { session } = await stagePlaygroundSession(workspace, invocation, request.variant, current);
      console.log(`Playground session ${request.variant}: ${session.plugins.length} plugins staged`);
    });
    const { generatedPrerequisiteArgumentsV1 } = await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts");
    const { generatedScanPortsV1 } = await import("../📡️scan-feed/🟦️.ts");
    const generatedPorts = {
      ...generatedScanPortsV1(workspace),
      signal: invocation.control.signal,
      report: (stage: import("../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts").ScriptProgress["stage"]) => advanceScriptInvocation(invocation, "playground:generated-inputs", stage),
    };
    const generated = request.renderer === "react"
      ? await reactPlaygroundGeneratedArgumentsV1(workspace, request.variant, runtimeCatalogProjectionRootV1(), generatedPorts)
      : await generatedPrerequisiteArgumentsV1(workspace, generatedPorts);
    if (request.renderer === "native") {
      await prepareNativeRuntimeAssets(workspace, invocation);
      await runNativePlayground(workspace, invocation, request.variant, request.profile, generated, request.freshLane === true, readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot);
      return;
    }
    await ensureBrowserSupport(workspace, invocation, request.profile);
    if (request.renderer === "wgpu") {
      if (request.variant === "generation3d") await ensureWgpuBrowserInputsV1(workspace, invocation, generated);
      else await ensureWgpuRenderer(workspace, invocation, request.profile, generated);
    }
    const emitterPin = request.publishedEmitter === undefined ? undefined : descriptorEmitterPinArgumentsV1(request.publishedEmitter, request.profile, process.platform);
    const componentPassStrategy = request.renderer === "react" && request.profile === "prototype" ? "per-component" : "grouped";
    const { componentIds, restaged } = await ensureBootComponents(workspace, invocation, request.variant, request.profile, generated, emitterPin, request.freshLane === true, componentPassStrategy);
    await ensurePlaygroundEngines(workspace, invocation, request.variant);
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
      const required: Parameters<typeof serveWgpuPlayground>[5] = request.variant === "generation3d" ? {componentIds, generated, hostId: playgroundCatalog().find(row => row.variant === request.variant)?.pluginId ?? request.variant, freshLane: request.freshLane === true, strategy: componentPassStrategy, ...(emitterPin === undefined ? {} : {emitterPin})} : undefined;
      await serveWgpuPlayground(workspace, invocation, request.variant, request.profile, activationRequired, required);
      return;
    }
    const contribution = loadDevContribution(workspace, resolvePlaygroundFilter(request.variant));
    const facet = frameworkOsEngineFacetV1(contribution?.browserSessionFactories ?? []);
    const products = repositoryCachePartitionRootDataV1(workspace, "products");
    const puzzle = request.variant === "s" && facet === "play" ? frameworkOsEngineDeliveriesV1(products, {version: 1, mode: request.profile, facet}).find(delivery => delivery.id === "puzzle") : undefined;
    if (request.variant === "s" && facet === "play" && !puzzle) throw Error("Declared Puzzle engine required");
    const deferPuzzle = puzzle !== undefined && publicationMissing(puzzle.root, [".semio-artifact.json", ...puzzle.files]);
    await ensureRendererEngines(workspace, invocation, request.variant, request.profile, deferPuzzle);
    const bundle = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
    const lane = [request.variant, request.renderer, request.profile];
    const hostId = playgroundCatalog().find(row => row.variant === request.variant)?.pluginId ?? request.variant;
    const required = request.variant === "sourcing" || request.variant === "generation3d" ? componentIds : undefined;
    const modules = builtPluginModulesRootIn(workspace, request.profile);
    const { stagedComponentFacts } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
    const verdicts = () => [...componentIds].map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, workspace), {}));
    const pathFor = (id: string) => join(modules, moduleDirectoryName(id, runtimeCatalogBuildInventoryV1().moduleDirectories));
    let activate = activationRequired;
    const attempt = async () => {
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
          publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot))) throw Error("Activation receipt omits required boot components");
        const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts");
        if (deferPuzzle) {
          const {withLazyPuzzleProducerV1} = await import("./🕸️lazy/🏭️puzzle/🟦️.ts");
          await withLazyPuzzleProducerV1(workspace, current, channel => new ServeScript(bundle, workspace, current).runWithLazyPuzzle(lane, channel));
        } else await new ServeScript(bundle, workspace, current).run(lane);
      });
      if (outcome.status === "failed") throw outcome.error;
    };
    const refresh = async () => {
      if (required) {
        const rows = verdicts(), decision = requiredBootDecisionV1(required, rows);
        if (decision.action === "refuse") requireBootVerdictsV1(required, rows, pathFor);
        const selected = new Set(decision.stale);
        for (const pass of playgroundComponentPassesV1(hostId, selected, request.freshLane === true && selected.has(hostId), componentPassStrategy))
          await preparePlaygroundModels(workspace, invocation, pass.selected, request.profile, "browser", generated, emitterPin, pass.freshLane);
      } else await preparePlaygroundModels(workspace, invocation, new Set([hostId]), request.profile, "browser", generated, emitterPin, request.freshLane === true);
      activate = true;
    };
    if (required) await retryRequiredActivationV1(required, attempt, refresh, {signal: invocation.control.signal});
    else await retryHostActivationV1(hostId, attempt, refresh, {signal: invocation.control.signal});
  } finally {
    if (previousCatalog === undefined) delete process.env.SEMIO_PLUGIN_CATALOG;
    else process.env.SEMIO_PLUGIN_CATALOG = previousCatalog;
  }
}
