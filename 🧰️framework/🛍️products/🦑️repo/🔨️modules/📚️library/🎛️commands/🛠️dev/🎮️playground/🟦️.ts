import { lstatSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { BundleScript, withContainedScriptInvocationV1, type ScriptCommand, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { advanceScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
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
import { publishedCargoArtifactDirectoryV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { rootDevPlaygroundRequestV1 } from "../🌱️birth/📨️playground-request/🟦️.ts";
import { playgroundActivationRequiredV1, playgroundComponentPassesV1, runPlaygroundComponentPassesV1 } from "./🧮️passes/🟦️.ts";
import { nativeHostFilesystemViewV1, nativeHostTaskV1 } from "../../../🎮️playground/🖥️native-host/🟦️.ts";
import { createNativeHostSourceEditReceiverV1 } from "../../../🎮️playground/🖥️native-host/🔁️churn/🟦️.ts";
import { issueStoreReceiptV1, settleStoreReceiptV1 } from "../../../🏗️build/🧾️store-receipt/🟨️.mjs";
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
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  if (!publicationMissing(fontAssetPublicationRootV1(products, mode), [".semio-artifact.json", FONT_ASSET])) return;
  const compiler = repositoryCachePartitionRootDataV1(workspace, "rust");
  const tool = join(workspace, PLAYGROUND_FONT_TOOL_V1);
  if (publicationMissing(publishedCargoArtifactDirectoryV1(compiler, join(tool, "Cargo.toml"), mode), [".semio-artifact.json"])) {
    const { FontAssetToolBuildScript } = await import("../../../../../../../🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/📜️script.ts");
    await new FontAssetToolBuildScript(tool, workspace, invocation).run([]);
  }
  const { FontsScript, ROOT } = await import("../../../../../../💻️os/🔨️modules/♾️infinite/🧪️tests/🔬️rust-package-commands/🟦️.ts");
  await new FontsScript(ROOT, workspace, invocation).run([]);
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

const WGPU_RENDERER = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";

export async function currentWgpuRendererWasmV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", outputDirectory: string): Promise<boolean> {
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
  const taxonomy = JSON.parse(readFileSync(join(workspace, library, "🔣️taxonomy.json"), "utf8"));
  const fixtureCollections = ["fixtures", "test-tube-fixtures"].flatMap(id => ["fixtures", "examples"].filter(slug => new RegExp(taxonomy.semanticDirectoryKinds[id].slugPattern, "u").test(slug)).map(slug => taxonomy.semanticDirectoryKinds[id].emoji + slug));
  return withRepositoryCompilerStoreV1(workspace, mode, createIssuedResourceControlV1(invocation, "playground:wgpu-witness", 0), scriptInvocationEnvironment(invocation, process.env), async (compiler, phaseControl) => verifyWgpuCompilerStoreV1(compiler.storage, async () => {
    const environment = compiler.environment, directories = cargoDirectories(workspace, environment);
    const control = cargoProvenancePhysicalControlV1({ cancelled: () => phaseControl.signal.aborted, deadlineMs: 86_400_000, remainingMs: () => phaseControl.remainingMilliseconds(), onProgress: () => {} });
    const physical = new CurrentPhysicalOwnerV1(workspace, control), cacheRoot = unitCacheRootV1(compiler.root);
    const compilerCurrent = (observation: Parameters<typeof runtimeCargoObservationCurrentV1>[0], current: Parameters<typeof runtimeCargoObservationCurrentV1>[1]["physical"]) => runtimeCargoObservationCurrentV1(observation, { root: workspace, cwd: observation.cwd, outDirectory: "", buildDirectory: directories.build, buildOwned: (directory: string) => laneBuildDirectoryOwnedV1(cacheRoot, directory), cargoHome: resolve(environment.CARGO_HOME!), fixtureCollections, physical: current });
    const current = await findCurrentLaneWasmV1(cacheRoot, (receipt: Parameters<typeof runtimeWasmObservationCurrentV1>[0]) => runtimeWasmObservationCurrentV1(receipt, { root: workspace, codeRoot, profile: mode, manifest, workspaceManifest: resolve(workspace, cargoWorkspaceForManifest(workspace, relative(workspace, manifest).replaceAll("\\", "/")).manifest), outputDirectory, owner, physical, compilerCurrent }));
    return current !== undefined;
  }));
}

async function ensureWgpuRenderer(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release", generated: readonly (readonly string[])[]): Promise<void> {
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

async function serveWgpuPlayground(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", restaged: boolean): Promise<void> {
  const playground = playgroundCatalog().find(row => row.variant === variant);
  if (!playground) throw Error(`Missing generated playground ${variant}`);
  const runtime = developmentRuntimeRoot(workspace, variant, mode, "wgpu");
  if (restaged || publicationMissing(join(runtime, "activation"), [ACTIVATION_RECEIPT_FILE])) {
    const bundle = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
    const lane = [variant, "wgpu", mode];
    const { PreparationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🧰️preparation/🟦️.ts");
    const { ActivationScript } = await import("../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts");
    await new PreparationScript(bundle, workspace, invocation).run(lane);
    await new ActivationScript(bundle, workspace, invocation).run(lane);
  }
  const { ServeScript } = await import("../../../../../../💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts");
  const args = [variant, mode, "--port", String(playground.ports.wgpu)];
  if (playground.compositionConfigPath !== undefined) args.push("--composition", playground.compositionConfigPath);
  await new ServeScript(join(workspace, WGPU_RENDERER, "🌐️server"), workspace, invocation).run(args);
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
    await settleStoreReceiptV1(declaration, issued, { succeeded: true, startedAtMs });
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

async function runNativePlayground(workspace: string, invocation: ScriptInvocation, variant: string, mode: "prototype" | "release", generated: readonly (readonly string[])[], freshLane = false, sourceRoot = workspace): Promise<void> {
  const { withPlaygroundSessionV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts");
  const { componentModelLayoutV1, componentModelGenerationPathV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts");
  const { readComponentModelHeadFileV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/🧭️head/🟦️.ts");
  const { readComponentSourceVerdictV1 } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
  const { default: modelSchema } = await import("../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/🧬️schema/🔣️.json", { with: { type: "json" } });
  const products = repositoryCachePartitionRootDataV1(workspace, "products");
  const { missing, host } = await withPlaygroundSessionV1(workspace, invocation, variant, async (session, projection) => {
    const row = projection.playgrounds.find(playground => playground.variant === variant);
    if (!row) throw Error(`Missing native playground ${variant}`);
    const missing = new Set<string>();
    for (const { pluginId } of session.plugins) {
      const entry = projection.entries.find(candidate => candidate.pluginId === pluginId);
      if (!entry) throw Error(`Missing Native component declaration: ${pluginId}`);
      const layout = componentModelLayoutV1(products, { version: 1, mode, pluginId, cratePath: entry.cratePath });
      const head = await readComponentModelHeadFileV1(layout.head);
      if (!head) { missing.add(pluginId); continue; }
      const directory = componentModelGenerationPathV1(layout, head.generation);
      if (publicationMissing(directory, [".semio-artifact.json", ...Object.values(modelSchema.definitions.Protocol.const)]) || readComponentSourceVerdictV1(directory, sourceRoot).kind !== "current") missing.add(pluginId);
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

/** 🎮️ Prepares and runs the publications required by the original playground request. */
export async function serveRootPlaygroundV1(workspace: string, invocation: ScriptInvocation, argv: readonly string[]): Promise<void> {
  const request = rootDevPlaygroundRequestV1(argv);
  if (!request) throw Error("usage: dev playground <variant> <react|wgpu|native> <prototype|release> [--published-emitter <binary:receipt:index> for React prototype] [--fresh-lane]");
  const original = readOwnedBuildInvocationV1(workspace, invocation, argv);
  if (original.buildMode !== request.profile) throw Error("Playground profile must match the original native request");
  issueRepositoryScriptProvidersV1(process.env);
  const previousCatalog = process.env.SEMIO_PLUGIN_CATALOG;
  process.env.SEMIO_PLUGIN_CATALOG = await ensurePlaygroundCatalogV1(workspace, invocation);
  try {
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
    if (request.renderer === "wgpu") await ensureWgpuRenderer(workspace, invocation, request.profile, generated);
    const emitterPin = request.publishedEmitter === undefined ? undefined : descriptorEmitterPinArgumentsV1(request.publishedEmitter, request.profile, process.platform);
    const componentPassStrategy = request.renderer === "react" && request.profile === "prototype" ? "per-component" : "grouped";
    const { componentIds, restaged } = await ensureBootComponents(workspace, invocation, request.variant, request.profile, generated, emitterPin, request.freshLane === true, componentPassStrategy);
    await ensurePlaygroundEngines(workspace, invocation, request.variant);
    const activationRoot = join(developmentRuntimeRoot(workspace, request.variant, request.profile, request.renderer), "activation");
    const activationRequired = restaged || sessionRefreshed || playgroundActivationRequiredV1(request.variant, request.profile, componentIds,
      publicationMissing(activationRoot, [ACTIVATION_RECEIPT_FILE]) ? undefined : readActivationReceipt(activationRoot));
    if (request.renderer === "wgpu") {
      await serveWgpuPlayground(workspace, invocation, request.variant, request.profile, activationRequired);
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
    const required = request.variant === "sourcing" ? componentIds : undefined;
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
