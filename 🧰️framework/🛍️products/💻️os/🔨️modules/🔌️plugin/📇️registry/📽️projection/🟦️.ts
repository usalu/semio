import { readNativeCatalogV1 } from "../📥️runtime/🟦️.ts";
import neutralPublication from "../📣️publication/🔣️.json" with { type: "json" };
import {parseCatalogPublicationV1,publicationIncludesPackageV1,publicationPackageRootsV1,type CatalogPublicationV1} from "../📣️publication/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { CatalogObservationV1 } from "../🧾️catalog-receipt/🟦️.ts";
import { CATALOG_RECEIPT_FILE, catalogInputsDigestV1, catalogReceiptCurrentV1, readCatalogReceiptV1, recordingCatalogViewV1, writeCatalogReceiptV1 } from "../🧾️catalog-receipt/🟦️.ts";
import { defaultPlaygroundVariant } from "../🎮️playground/⭐️default/🟦️.ts";
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, readSync, rmSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { isDeepStrictEqual } from "node:util";
import type { RegistryCatalogInputView } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { discoverCatalogPackages, registryCatalogProjectedInputView, discoverPackageProblems, parseRegistryCatalogProjection, registryCatalogInputView, validateGeneratorContractsAgainstWorkspace, publicationComponentAdmission, renderOwnerPublications } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { BundleScript } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {buildModesV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { MODULE_BRIDGE_FILE, MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE, componentOwnerRootV1, moduleDirectoryName, parseModuleDirectories, type ModuleDirectory } from "../📦️deployment/🟦️.ts";
import { validateDescriptors } from "../🛂️descriptor-verification/🟦️.ts";
import { ON_ARTIFACT_KIND_PREFIX, PLUGIN_AREAS, PLUGIN_AREAS_STATE, type DeployedRegistryEntryV1, REGISTRY_DIAGNOSTICS_FILE, type RegistryChannelDiagnosticV1, REGISTRY_INPUT_DISCOVERY, TAXONOMY, generateComponentSourceRegistry, generatePluginRegistry, generatePluginRegistryReport } from "../🔎️discovery/🟦️.ts";
import { type FrameworkPackageEntry, emitFrameworkPackagesTypeScript, generateFrameworkPackageRegistry } from "../🧰️framework-catalog/🟦️.ts";
import type { AssetSpecRow, PlaygroundEntry } from "../🎮️playground/📋️contract/🟦️.ts";
import { generatePlaygroundRegistry, generateWithheldPlaygroundRegistry, projectPlaygroundRegistryV1 } from "../🎮️playground/🔎️discovery/🟦️.ts";
import { buildPlaygroundSession } from "../🎮️playground/🧭️session/🟦️.ts";
import { GENERATED_CATALOG_PROJECTION, type GeneratedCatalogProjection, filterProjectedPluginRegistry, registryModuleDirectories } from "../📖️catalog-view/🟦️.ts";
import { findNewContractPluginRoots, validatePlaygroundRegistry, validateTaxonomyTree } from "../🗿️taxonomy-validation/🟦️.ts";
import { SHIPPED_COMPONENT_PROFILE, componentDeliverableV1 } from "../../📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🟦️.ts";
import {withCatalogFileStagingV1,withCatalogPublicationV1,writeCatalogFileV1} from "../📦️catalog-file/🟦️.ts";


export function emitTypeScript(entries: DeployedRegistryEntryV1[], directories: readonly ModuleDirectory[], outputRoot = parseCatalogPublicationV1(neutralPublication).outputRoot): string {
  const moduleImport = (path: string) => { const value = relative(join(outputRoot,"🧩️plugins"), path).replaceAll("\\", "/"); return value.startsWith(".") ? value : "./"+value; };
  registryModuleDirectories(entries);
  parseModuleDirectories({version:1,modules:directories});
  const pluginEntries = entries.filter((entry) => entry.role === "plugin");
  const extensionEntries = entries.filter((entry) => entry.role === "extension");
  const hostRows = entries
    .filter((entry) => entry.host)
    .map((entry) => `\t{ pluginId: ${JSON.stringify(entry.pluginId)}, landingAppId: ${JSON.stringify(entry.host!.landingAppId)}, hostAppId: ${JSON.stringify(entry.host!.hostAppId)} },`)
    .join("\n");
  const formatTargetRow = (entry: DeployedRegistryEntryV1) => {
    const host = entry.host ? `, host: { landingAppId: ${JSON.stringify(entry.host.landingAppId)}, hostAppId: ${JSON.stringify(entry.host.hostAppId)} }` : "";
    const extendsHost = entry.extends ? `, extends: ${JSON.stringify(entry.extends)}` : "";
    const executionMode = entry.executionMode ? `, executionMode: ${JSON.stringify(entry.executionMode)}` : "";
    const tags = entry.tags?.length ? `, tags: ${JSON.stringify(entry.tags)}` : "";
    return `\t{ pluginId: ${JSON.stringify(entry.pluginId)}, directoryName: parseInstallationDirectoryV1(${JSON.stringify(entry.directoryName)}), packageId: ${JSON.stringify(entry.packageId)}, packageName: ${JSON.stringify(entry.packageName)}, cratePath: ${JSON.stringify(entry.cratePath)}, wasmOut: ${JSON.stringify(entry.wasmOut)}, role: ${JSON.stringify(entry.role)}, capabilities: ${JSON.stringify(entry.capabilities)}, contributes: ${JSON.stringify(entry.contributes)}, consumes: ${JSON.stringify(entry.consumes)}, dependsOn: ${JSON.stringify(entry.dependsOn)}, activationEvents: ${JSON.stringify(entry.activationEvents)}, extensionPoints: ${JSON.stringify(entry.extensionPoints)}${tags}${extendsHost}${host}${executionMode} },`;
  };
  const pluginRows = pluginEntries.map(formatTargetRow).join("\n");
  const extensionRows = extensionEntries.map(formatTargetRow).join("\n");
  return `/** @generated by framework/plugin/registry/script.ts — do not edit. */
import { MODULE_BRIDGE_FILE, MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE, moduleDirectoryName, parseModuleDirectories } from "${moduleImport("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts")}";
import { parseInstallationDirectoryV1, type InstallationDirectoryV1 } from "${moduleImport("🧰️framework/🔨️modules/🪪️identity/📁️installation/🟦️.ts")}";
export type PluginHostMetadata = {
\treadonly landingAppId: string;
\treadonly hostAppId: string;
};

export type PluginHostConfig = PluginHostMetadata & {
\treadonly pluginId: string;
};

/** 🔏️ This module is bundled verbatim into the committed browser artifacts
 * (\`🧊️wgpu/🎞️frame-worker/🤖️generated/🟨️.js\`), so every row it carries must be a pure
 * function of TRACKED sources. Per-build artifact identity — \`wasmSha256\`/\`coreWasmSha256\`/
 * \`descriptorSha256\` — changes on every plugin core rebuild and therefore lives ONLY in the descriptor
 * pair and \`🤖️generated/🔌️plugins.json\`, where \`validateCatalogDescriptorValue\` still verifies it. */
export type PluginBuildTarget = {
\treadonly pluginId: string;
\treadonly tags?: readonly string[];
\treadonly directoryName: InstallationDirectoryV1;
\treadonly packageId: string;
\treadonly packageName: string;
\treadonly cratePath: string;
\treadonly wasmOut: string;
\treadonly role: "plugin" | "extension";
\treadonly extends?: string;
\treadonly capabilities: readonly string[];
\treadonly contributes: readonly string[];
\treadonly consumes: readonly string[];
\t/** 🔗️ The runtime actor dependencies this crate declares in
\t * \`[package.metadata.semio].depends-on\` (extension's \`extends\` target always first) — never its
\t * build-time Cargo library links; see \`DeployedRegistryEntryV1.dependsOn\` in
\t * \`📇️registry/📜️script.ts\`. */
\treadonly dependsOn: readonly string[];
\treadonly host?: PluginHostMetadata;
\t/** 🎬️ See \`DeployedRegistryEntryV1.activationEvents\` in \`📇️registry/📜️script.ts\`. */
\treadonly activationEvents: readonly string[];
\t/** 🧩️ See \`DeployedRegistryEntryV1.extensionPoints\` in \`📇️registry/📜️script.ts\`. */
\treadonly extensionPoints: readonly string[];
\treadonly executionMode: string;
};

export const PLUGIN_HOST_CONFIGS: readonly PluginHostConfig[] = [
${hostRows}
];

export const PLUGIN_BUILD_TARGETS: readonly PluginBuildTarget[] = [
${pluginRows}
];

export const EXTENSION_TARGETS: readonly PluginBuildTarget[] = [
${extensionRows}
];

export const COMPONENT_MODULE_DIRECTORIES = parseModuleDirectories({
\tversion: 1,
\tmodules: ${JSON.stringify(directories)},
});

export const PROGRAM_TARGETS = PLUGIN_BUILD_TARGETS.map((target) => ({
\tpluginId: target.pluginId,
\tmoduleUrl: \`\${MODULE_PLUGIN_ROUTE}/\${moduleDirectoryName(target.pluginId, COMPONENT_MODULE_DIRECTORIES)}/\${MODULE_BRIDGE_FILE}\`,
}));

export const pluginModuleUrl = (pluginId: string) =>
\t\`\${MODULE_PLUGIN_ROUTE}/\${moduleDirectoryName(pluginId, COMPONENT_MODULE_DIRECTORIES)}/\${MODULE_BRIDGE_FILE}\`;

export const extensionModuleUrl = (extensionId: string) =>
\t\`\${MODULE_EXTENSION_ROUTE}/\${moduleDirectoryName(extensionId, COMPONENT_MODULE_DIRECTORIES)}/\${MODULE_BRIDGE_FILE}\`;
`;
}


export function emitAssetSpecTypeScript(asset: AssetSpecRow): string {
  const fields = [`kind: ${JSON.stringify(asset.kind)}`, `route: ${JSON.stringify(asset.route)}`];
  if (asset.upstream !== undefined) fields.push(`upstream: ${JSON.stringify(asset.upstream)}`);
  if (asset.cache !== undefined) fields.push(`cache: ${JSON.stringify(asset.cache)}`);
  if (asset.userAgent !== undefined) fields.push(`userAgent: ${JSON.stringify(asset.userAgent)}`);
  if (asset.maxZoom !== undefined) fields.push(`maxZoom: ${asset.maxZoom}`);
  if (asset.staticDelivery !== undefined) fields.push(`staticDelivery: ${JSON.stringify(asset.staticDelivery)}`);
  if (asset.root !== undefined) fields.push(`root: ${JSON.stringify(asset.root)}`);
  if (asset.catalog !== undefined) fields.push(`catalog: ${JSON.stringify(asset.catalog)}`);
  return `{ ${fields.join(", ")} }`;
}


export function emitPlaygroundsTypeScript(playgrounds: readonly PlaygroundEntry[], outputRoot = parseCatalogPublicationV1(neutralPublication).outputRoot): string {
  const assetImport = relative(join(outputRoot,"🎮️playgrounds"), "🧰️framework/🔨️modules/🖼️assets/🔍️resolver/🧭️dispatch/🟦️.ts").replaceAll("\\", "/");
  const defaultVariant = defaultPlaygroundVariant(playgrounds.map(({ variant, catalogDefault }) => ({ variant, ...(catalogDefault === undefined ? {} : { catalogDefault }) })));
  const rows = playgrounds
    .map((entry) => {
      const catalogDefault = entry.catalogDefault === undefined ? "" : `, catalogDefault: ${entry.catalogDefault}`;
      const guests = entry.guests === undefined ? "" : `, guests: ${JSON.stringify(entry.guests)}`;
      const app = entry.app !== undefined ? `, app: ${JSON.stringify(entry.app)}` : "";
      const brand = entry.brand !== undefined ? `, brand: ${JSON.stringify(entry.brand)}` : "";
      const devContribution = entry.devContribution !== undefined ? `, devContribution: ${JSON.stringify(entry.devContribution)}` : "";
      const composition = entry.compositionConfigPath === undefined ? "" : `, compositionConfigPath: ${JSON.stringify(entry.compositionConfigPath)}`;
      const mcpHost = entry.mcpHost !== undefined ? `, mcpHost: ${JSON.stringify(entry.mcpHost)}` : "";
      const nativeHost = (entry.nativeHost !== undefined ? `, nativeHost: ${JSON.stringify(entry.nativeHost)}` : "")+(entry.nativeLaunchPolicy!==undefined?`, nativeLaunchPolicy: ${JSON.stringify(entry.nativeLaunchPolicy)}`:"");
      const distDir = entry.distDir !== undefined ? `, distDir: ${JSON.stringify(entry.distDir)}` : "";
      const userPorts = entry.userPorts !== undefined ? `, userPorts: { react: ${JSON.stringify(entry.userPorts.react)}, wgpu: ${JSON.stringify(entry.userPorts.wgpu)} }` : "";
      const facts = [["hub", entry.hub], ["dataDir", entry.dataDir], ["userDataDir", entry.userDataDir], ["localOnly", entry.localOnly], ["viewerPath", entry.viewerPath]].filter(([, value]) => value !== undefined).map(([key, value]) => `, ${key}: ${JSON.stringify(value)}`).join("");
      const assets = entry.assets.map(emitAssetSpecTypeScript).join(", ");
      return `\t{ variant: ${JSON.stringify(entry.variant)}, pluginId: ${JSON.stringify(entry.pluginId)}${guests}, cratePath: ${JSON.stringify(entry.cratePath)}${catalogDefault}${app}${brand}${devContribution}${composition}${nativeHost}${mcpHost}${distDir}, aliases: ${JSON.stringify(entry.aliases)}, ports: { react: ${entry.ports.react}, wgpu: ${entry.ports.wgpu} }${userPorts}${facts}, examples: ${JSON.stringify(entry.examples)}, engines: ${JSON.stringify(entry.engines)}, assets: [${assets}] },`;
    })
    .join("\n");
  return `/** @generated by framework/plugin/registry/script.ts — do not edit. */
import type { AssetDeliveryDeclarationV1 } from "${assetImport.startsWith(".") ? assetImport : "./"+assetImport}";

export type PlaygroundBuildTarget = {
\treadonly variant: string;
\treadonly catalogDefault?: boolean;
\treadonly pluginId: string;
\treadonly guests?: readonly string[];
\treadonly cratePath: string;
\treadonly app?: string;
\treadonly brand?: string;
\treadonly devContribution?: string;
\treadonly compositionConfigPath?: string;
\treadonly nativeHost?: { readonly cratePath: string; readonly project: string; readonly package: string; readonly binary: string; readonly target: string };
\treadonly nativeLaunchPolicy?: string;
\treadonly mcpHost?: { readonly cratePath: string; readonly project: string; readonly package: string; readonly binary: string; readonly target: string };
\treadonly distDir?: string;
\treadonly aliases: readonly string[];
\treadonly ports: { readonly react: number; readonly wgpu: number };
\treadonly userPorts?: { readonly react: readonly number[]; readonly wgpu: readonly number[] };
\treadonly hub?: string;
\treadonly dataDir?: string;
\treadonly userDataDir?: string;
\treadonly localOnly?: boolean;
\treadonly viewerPath?: string;
\treadonly examples: readonly string[];
\treadonly engines: readonly string[];
\treadonly assets: readonly AssetDeliveryDeclarationV1[];
};

export const PLAYGROUND_BUILD_TARGETS: readonly PlaygroundBuildTarget[] = [
${rows}
];

/** ⭐️The optional catalog default explicitly declared by a present playground owner. */
export const DEFAULT_PLAYGROUND_VARIANT: string | undefined = ${JSON.stringify(defaultVariant) ?? "undefined"};
`;
}

//#endregion 🔖️SurfaceScaffolder

/** 🧪️Checks every present playground against its own host metadata and component inventory. */
export function validatePlaygroundSessions(repoRoot: string, projection: GeneratedCatalogProjection = { entries: generatePluginRegistry(repoRoot), playgrounds: generatePlaygroundRegistry(repoRoot) }): string[] {
  const errors: string[] = [];
  const inventory = registryModuleDirectories(projection.entries);
  for (const playground of projection.playgrounds) {
    const owner = projection.entries.find(entry => entry.pluginId === playground.pluginId);
    if (!owner) { errors.push(`playground "${playground.variant}" has no declared component owner`); continue; }
    const session = buildPlaygroundSession(playground.variant, projection);
    const hostMode = owner.host !== undefined && playground.app === undefined;
    const selected = filterProjectedPluginRegistry(projection, playground.guests ? playground.variant : hostMode ? undefined : playground.pluginId);
    if (playground.guests && (!hostMode || playground.guests.some(guest => !selected.some(entry => entry.pluginId === guest)))) errors.push(`playground "${playground.variant}" needs a host component that loads its guests`);
    if (session.registryPluginId !== owner.pluginId || session.defaultAppId !== playground.app || session.hostMode !== hostMode || !isDeepStrictEqual(session.host, owner.host) || !isDeepStrictEqual(session.plugins.map(entry => entry.pluginId), selected.map(entry => entry.pluginId))) errors.push(`playground "${playground.variant}" lost its owner selection or host metadata`);
    for (const entry of selected) {
      const actual = session.plugins.find(candidate => candidate.pluginId === entry.pluginId);
      const moduleUrl = `${entry.role === "extension" ? MODULE_EXTENSION_ROUTE : MODULE_PLUGIN_ROUTE}/${moduleDirectoryName(entry.pluginId, inventory)}/${MODULE_BRIDGE_FILE}`;
      const dependencies = entry.dependsOn.map(pluginId => ({ pluginId }));
      if (!actual || actual.moduleUrl !== moduleUrl || !isDeepStrictEqual(actual.dependencies, dependencies)) errors.push(`playground "${playground.variant}" lost the module route or dependencies of "${entry.pluginId}"`);
      for (const dependency of entry.dependsOn) if (!selected.some(candidate => candidate.pluginId === dependency)) errors.push(`playground "${playground.variant}" omits required dependency "${dependency}"`);
    }
  }
  return errors;
}

export function emitRustHosts(entries: DeployedRegistryEntryV1[], playgrounds: PlaygroundEntry[]): string {
  const hostRows = entries
    .filter((entry) => entry.host)
    .map((entry) => `    PluginHostConfig { plugin_id: ${JSON.stringify(entry.pluginId)}, landing_app_id: ${JSON.stringify(entry.host!.landingAppId)}, host_app_id: ${JSON.stringify(entry.host!.hostAppId)} },`)
    .join("\n");
  const variantRows = playgrounds.map((entry) => `    (${JSON.stringify(entry.variant)}, ${JSON.stringify(entry.pluginId)}),`).join("\n");
  const aliasRows = playgrounds.flatMap((entry) => entry.aliases.map((alias) => `    (${JSON.stringify(alias)}, ${JSON.stringify(entry.pluginId)}),`)).join("\n");
  const variantAppRows = playgrounds.filter((entry) => entry.app).map((entry) => `    (${JSON.stringify(entry.variant)}, ${JSON.stringify(entry.app)}),`).join("\n");
  const aliasAppRows = playgrounds.flatMap((entry) => entry.app ? entry.aliases.map((alias) => `    (${JSON.stringify(alias)}, ${JSON.stringify(entry.app)}),`) : []).join("\n");
  const ownerByArtifactKind = new Map<string, string>();
  for (const entry of [...entries].sort((left, right) => left.pluginId.localeCompare(right.pluginId))) {
    for (const event of entry.activationEvents) {
      if (!event.startsWith(ON_ARTIFACT_KIND_PREFIX)) continue;
      const kind = event.slice(ON_ARTIFACT_KIND_PREFIX.length);
      if (!ownerByArtifactKind.has(kind)) ownerByArtifactKind.set(kind, entry.pluginId);
    }
  }
  const artifactKindRows = [...ownerByArtifactKind]
    .sort(([leftKind], [rightKind]) => leftKind.localeCompare(rightKind))
    .map(([kind, pluginId]) => `    (${JSON.stringify(kind)}, ${JSON.stringify(pluginId)}),`)
    .join("\n");
  return `// @generated by framework/plugin/registry/script.ts — do not edit.

pub struct PluginHostConfig {
    pub plugin_id: &'static str,
    pub landing_app_id: &'static str,
    pub host_app_id: &'static str,
}

pub const PLUGIN_HOST_CONFIGS: &[PluginHostConfig] = &[
${hostRows}
];

const PLAYGROUND_VARIANT_REGISTRY_IDS: &[(&str, &str)] = &[
${variantRows}
${aliasRows}
];

const PLAYGROUND_VARIANT_APP_IDS: &[(&str, &str)] = &[
${variantAppRows}
${aliasAppRows}
];

pub fn resolve_registry_plugin_id(plugin_filter: &str) -> &str {
    for (variant, plugin_id) in PLAYGROUND_VARIANT_REGISTRY_IDS {
        if *variant == plugin_filter {
            return plugin_id;
        }
    }
    plugin_filter
}

pub fn resolve_playground_app_id(plugin_filter: &str) -> Option<&'static str> {
    PLAYGROUND_VARIANT_APP_IDS.iter().find_map(|(variant, app_id)| (*variant == plugin_filter).then_some(*app_id))
}

pub fn resolve_plugin_host_config(plugin_filter: &str) -> Option<&'static PluginHostConfig> {
    let registry_id = resolve_registry_plugin_id(plugin_filter);
    PLUGIN_HOST_CONFIGS.iter().find(|entry| entry.plugin_id == registry_id)
}

pub fn is_space_mode(plugin_filter: &str) -> bool {
    resolve_plugin_host_config(plugin_filter).is_some()
}

/// 🎬️ Every \`on-artifact-kind:<kind>\` the catalog declares, keyed by kind and owned by exactly one
/// plugin id (see \`claimOwnedArtifactKinds\` in \`📇️registry/🔎️discovery/🟦️.ts\`). Both kind namespaces a
/// descriptor declares are present: the crate's own \`ArtifactKindSpec.id\` and the artifact kind its app
/// surfaces name, which is what an opening coordinate parses to.
pub const PLUGIN_ARTIFACT_KIND_ACTIVATIONS: &[(&str, &str)] = &[
${artifactKindRows}
];

`;
}


/** 🗂️ Emits byte-neutral component identities and exact caller-selected mode resolution. */
export function emitRustArtifacts(entries: readonly Pick<DeployedRegistryEntryV1, "pluginId" | "cratePath" | "wasmOut">[], _repoRoot: string): string {
  const rows = entries.map((entry) => `    (${JSON.stringify(entry.pluginId)}, ${JSON.stringify(entry.cratePath)}, ${JSON.stringify(entry.wasmOut)}),`).join("\n");
  const modes=buildModesV1().map(mode=>`        ${JSON.stringify(mode)} => Ok(${JSON.stringify("dist/components/"+mode)}),`).join("\n");
  return `// @generated by framework/plugin/registry/script.ts — do not edit.

/// 🎚️ Selects one component deliverable from the original compiler/runtime mode.
pub fn plugin_component_directory(mode: &str) -> Result<&'static str, &'static str> {
    match mode {
${modes}
        _ => Err("Native component mode must be prototype or release"),
    }
}
pub const PLUGIN_WASM_ARTIFACTS: &[(&str, &str, &str)] = &[
${rows}
];
`;
}


/** 🗂️ The full generated catalog, rendered in memory once and consumed by both `generate`
 * (writes) and `check` (byte-compares) so the two can never disagree about what belongs in
 * `🤖️generated/`. `staleChannel: "exclude"` (dev generation, §21.4) withholds stale-channel plugins
 * with a diagnostic; the playground catalog (`🚀️playgrounds.json`, `🎮️playgrounds/🟦️.ts`) keeps their
 * source rows, because running a withheld variant is the path to re-describing its plugin. */
export function renderCatalogFiles(repoRoot: string, view: RegistryCatalogInputView = registryCatalogInputView(repoRoot, TAXONOMY), staleChannel: "refuse" | "exclude" = "refuse", publication: CatalogPublicationV1 = parseCatalogPublicationV1(neutralPublication)): { files: Record<string, string>; entries: DeployedRegistryEntryV1[]; diagnostics: RegistryChannelDiagnosticV1[]; playgrounds: PlaygroundEntry[]; frameworkPackages: FrameworkPackageEntry[] } {
  const roots = publicationPackageRootsV1(publication);
  const packages = roots.length ? discoverCatalogPackages(repoRoot, TAXONOMY, view, roots).filter(pkg => publicationIncludesPackageV1(publication, pkg.manifestPath)) : [];
  const { entries, diagnostics } = generatePluginRegistryReport(repoRoot, { packages, view, staleChannel });
  const playgrounds = projectPlaygroundRegistryV1(repoRoot, entries, view);
  const catalogPlaygrounds = [...playgrounds, ...generateWithheldPlaygroundRegistry(repoRoot, diagnostics, view)].sort((a, b) => a.variant.localeCompare(b.variant));
  const frameworkPackages = generateFrameworkPackageRegistry(repoRoot, packages);
  const sources = generateComponentSourceRegistry(repoRoot,{packages,view});
  return {
    entries,
    diagnostics,
    playgrounds,
    frameworkPackages,
    files: {
      "📣️publication.json": `${JSON.stringify(publication,null,2)}\n`,
      "🦀️catalog.json": emitNativeCatalogV1(entries,playgrounds),
      "🔌️plugins.json": `${JSON.stringify(entries, null, 2)}\n`,
      "🗂️sources.json": `${JSON.stringify(sources,null,2)}\n`,
      [REGISTRY_DIAGNOSTICS_FILE]: `${JSON.stringify(diagnostics, null, 2)}\n`,
      "🧩️plugins/🟦️.ts": emitTypeScript(entries, registryModuleDirectories(sources.flatMap(row => row.directoryName === undefined ? [] : [{pluginId:row.pluginId,directoryName:row.directoryName}])) , publication.outputRoot),
      "🎠️playgrounds.json": `${JSON.stringify(playgrounds, null, 2)}\n`,
      "🚀️playgrounds.json": `${JSON.stringify(catalogPlaygrounds, null, 2)}\n`,
      "🎮️playgrounds/🟦️.ts": emitPlaygroundsTypeScript(catalogPlaygrounds, publication.outputRoot),
      "🧰️framework.json": `${JSON.stringify(frameworkPackages, null, 2)}\n`,
      "🏗️framework/🟦️.ts": emitFrameworkPackagesTypeScript(frameworkPackages),
      "🖥️hosts/🦀️.rs": emitRustHosts(entries, playgrounds),
      "🗿️artifacts/🦀️.rs": emitRustArtifacts(entries, repoRoot),
      ...renderOwnerPublications(repoRoot, packages, view, Object.fromEntries(entries.map((entry) => [componentLibraryManifestV1(entry.cratePath), publicationComponentAdmission(repoRoot, componentDeliverableV1(join(repoRoot, entry.cratePath), entry.packageName, SHIPPED_COMPONENT_PROFILE).wasm)]))).files,
      [GENERATED_CATALOG_PROJECTION]: `${JSON.stringify({version:1,entries,playgrounds,sources,catalogPlaygrounds,diagnostics})}\n`,
    },
  };
}


/** 🧩️ The library manifest a component crate is the cdylib of, so the owner publications a library declares admit the bytes of exactly
 * its component. */
export function componentLibraryManifestV1(componentCratePath: string): string {
  return `${componentOwnerRootV1(componentCratePath)}/📦️packages/🦀️rust/Cargo.toml`;
}


export function catalogOutputShape(files: Readonly<Record<string, string>>): { directories: string[]; files: string[] } {
  const directories = new Set<string>();
  for (const path of Object.keys(files)) {
    const parts = path.split("/");
    for (let length = 1; length < parts.length; length += 1) directories.add(parts.slice(0, length).join("/"));
  }
  const compare = (left: string, right: string): number => Buffer.from(left).compare(Buffer.from(right));
  return { directories: [...directories].sort(compare), files: Object.keys(files).sort(compare) };
}


export function catalogOutputInventory(outDir: string): { directories: string[]; files: string[] } {
  const directories: string[] = [], files: string[] = [];
  const visit = (directory: string, prefix: string): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = prefix ? `${prefix}/${entry.name}` : entry.name;
      if (entry.isDirectory()) { directories.push(path); visit(join(directory, entry.name), path); }
      else files.push(path);
    }
  };
  if (existsSync(outDir)) visit(outDir, "");
  const compare = (left: string, right: string): number => Buffer.from(left).compare(Buffer.from(right));
  return { directories: directories.sort(compare), files: files.sort(compare) };
}


export class GenerateScript extends BundleScript {
  readonly publication: CatalogPublicationV1;
  constructor(root:string,repoRoot:string,invocation:ScriptInvocation,publication:CatalogPublicationV1=parseCatalogPublicationV1(neutralPublication)){super(root,repoRoot,invocation); this.publication=publication;}
  async run(_segments: string[]): Promise<void> {
    const repoRoot = this.repoRoot, outDir = join(repoRoot, this.publication.outputRoot);
    await withCatalogPublicationV1(repoRoot, outDir, this.invocation, async control => {
      const recording = recordingCatalogViewV1(registryCatalogInputView(repoRoot, TAXONOMY), repoRoot);
      const { files, entries, diagnostics, playgrounds, frameworkPackages } = renderCatalogFiles(repoRoot, recording.view, "exclude", this.publication);
      control.signal.throwIfAborted();
      publishCatalogFilesV1(outDir,files);
      control.signal.throwIfAborted();
      writeCatalogReceiptV1(repoRoot, outDir, recording.observations());
      control.signal.throwIfAborted();
      if (!catalogFilesCurrentV1(outDir, files) || !catalogReceiptCurrentV1(repoRoot, outDir, registryCatalogInputView(repoRoot, TAXONOMY))) throw Error("Published catalog changed before settlement");
      console.log(`plugin registry catalog refreshed (${entries.length} plugin crates, ${playgrounds.length} playgrounds, ${frameworkPackages.length} framework packages) -> ${outDir}`);
      if (diagnostics.length) {
        console.warn(`plugin registry withheld ${diagnostics.length} plugin(s) until re-described (see 🤖️generated/${REGISTRY_DIAGNOSTICS_FILE}):`);
        for (const row of diagnostics) console.warn(`  - ${row.pluginId}: ${row.code === "stale-channel" ? `descriptor app channel ${JSON.stringify(row.descriptorChannel)} ≠ host ${row.hostChannel}` : row.code === "invalid-descriptor" ? `invalid descriptor: ${row.detail}` : `runtime dependency ${row.dependency} is withheld`}`);
      }
    });
  }
}


/** 🔏️ The observations a render of this publication depends on: the recorded ones of the receipt the present generator wrote, or those of a fresh recording render when there is none. */
export function catalogObservationsV1(repoRoot: string, publication: CatalogPublicationV1, view: RegistryCatalogInputView): readonly CatalogObservationV1[] {
  const receipt = readCatalogReceiptV1(repoRoot, join(repoRoot, publication.outputRoot));
  if (receipt !== undefined) return receipt.inputs;
  const recording = recordingCatalogViewV1(view, repoRoot);
  renderCatalogFiles(repoRoot, recording.view, "exclude", publication);
  return recording.observations();
}

/** 🔏️ Prints the digest of everything `generate` reads; the generating target declares it as its runtime input so a cache hit can never outlive a composition, descriptor, schema or generator change. */
export class InputsScript extends BundleScript {
  readonly publication: CatalogPublicationV1;
  readonly sources: readonly string[];
  constructor(root:string,repoRoot:string,invocation:ScriptInvocation,publication:CatalogPublicationV1,sources:readonly string[]){super(root,repoRoot,invocation); this.publication=publication;this.sources=sources;}
  run(_segments: string[]): void {
    const view = registryCatalogInputView(this.repoRoot, TAXONOMY);
    console.log(catalogInputsDigestV1(this.repoRoot, catalogObservationsV1(this.repoRoot, this.publication, view), view, this.sources));
  }
}


/** 🧾️ Emits exact registry bytes and stale removals without touching the output root. */
export class PreviewGeneratedScript extends BundleScript {
  readonly publication: CatalogPublicationV1;
  constructor(root:string,repoRoot:string,invocation:ScriptInvocation,publication:CatalogPublicationV1=parseCatalogPublicationV1(neutralPublication)){super(root,repoRoot,invocation); this.publication=publication;}
  run(_segments: string[]): void {
    const repoRoot = this.repoRoot;
    const protocol = process.env.SEMIO_GENERATOR_PREVIEW_PROTOCOL;
    const authority = REGISTRY_INPUT_DISCOVERY.previewInput;
    if (authority === undefined) throw new Error("Registry preview input contract required");
    if (protocol && protocol !== authority.protocol) throw new Error("Unknown registry preview protocol");
    const native = registryCatalogInputView(repoRoot, TAXONOMY);
    const cancelFile = process.env.SEMIO_GENERATOR_PREVIEW_CANCEL_FILE;
    const cancelPath = cancelFile ? relative(repoRoot, cancelFile).replaceAll("\\", "/") : undefined;
    if (cancelPath) native.kind(cancelPath);
    const checkCancellation = (): void => {
      if (!cancelFile) return;
      try { lstatSync(cancelFile); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return; throw error; }
      throw new Error("Registry preview cancelled");
    };
    const base: RegistryCatalogInputView = {
      entries(path) { checkCancellation(); return native.entries(path); },
      kind(path) { checkCancellation(); return native.kind(path); },
      readText(path) { checkCancellation(); return native.readText(path); },
      readBytes(path) { checkCancellation(); return native.readBytes(path); },
    };
    let payload = "";
    if (protocol) {
      const chunks: Buffer[] = [];
      let size = 0;
      while (true) {
        checkCancellation();
        const chunk = Buffer.alloc(Math.min(65536, authority.maxBytes - size + 1));
        const length = readSync(0, chunk, 0, chunk.length, null);
        if (!length) break;
        size += length;
        if (size > authority.maxBytes) throw new Error("Registry preview input exceeds its declared byte limit");
        chunks.push(chunk.subarray(0, length));
      }
      payload = Buffer.concat(chunks).toString("utf8");
    }
    const view = protocol ? registryCatalogProjectedInputView(repoRoot, TAXONOMY, parseRegistryCatalogProjection(payload, TAXONOMY), base) : base;
    const { files } = renderCatalogFiles(repoRoot, view, "exclude", this.publication);
    const outDir = join(repoRoot, this.publication.outputRoot);
    const rootPath = relative(repoRoot, outDir).replaceAll("\\", "/").normalize("NFC");
    const expected = catalogOutputShape(files), actual = catalogOutputInventory(outDir);
    const nodes = [
      { bytesBase64: "", mode: 0o755, nodeKind: "directory" as const, path: rootPath },
      ...expected.directories.map((path) => ({ bytesBase64: "", mode: 0o755, nodeKind: "directory" as const, path: `${rootPath}/${path.normalize("NFC")}` })),
      ...Object.entries(files).map(([name, content]) => ({ bytesBase64: Buffer.from(content).toString("base64"), mode: 0o644, nodeKind: "file" as const, path: `${rootPath}/${name.normalize("NFC")}` })),
    ].sort((left, right) => Buffer.from(left.path).compare(Buffer.from(right.path)));
    const expectedPaths = new Set([...expected.directories, ...expected.files]);
    const staleRemovals = [...actual.directories, ...actual.files].filter((path) => !expectedPaths.has(path)).map((path) => `${rootPath}/${path.normalize("NFC")}`).sort((left, right) => Buffer.from(left).compare(Buffer.from(right)));
    process.stdout.write(`${JSON.stringify({ contractId: "plugin-registry", nodes, schemaVersion: 1, staleRemovals })}\n`);
  }
}



/** 🔎️ Checks only bytes produced by generate, without taxonomy, asset or built-WASM diagnostics. */
export function catalogUnexpectedOutputPathsV1(expected:readonly string[],actual:readonly string[]):string[]{
  const paths=new Set(expected);
  return actual.filter(path=>path!==CATALOG_RECEIPT_FILE&&!paths.has(path));
}

export class CheckGeneratedScript extends BundleScript {
  readonly publication: CatalogPublicationV1;
  constructor(root:string,repoRoot:string,invocation:ScriptInvocation,publication:CatalogPublicationV1=parseCatalogPublicationV1(neutralPublication)){super(root,repoRoot,invocation); this.publication=publication;}
  run(_segments: string[]): void {
    const repoRoot = this.repoRoot;
    const { files } = renderCatalogFiles(repoRoot, undefined, "exclude", this.publication);
    const outDir = join(repoRoot, this.publication.outputRoot);
    const expected = catalogOutputShape(files), actual = catalogOutputInventory(outDir);
    const stale = Object.entries(files).filter(([name, content]) => !existsSync(join(outDir, name)) || readFileSync(join(outDir, name), "utf8") !== content).map(([name]) => name);
    stale.push(...catalogUnexpectedOutputPathsV1([...expected.directories, ...expected.files],[...actual.directories, ...actual.files]));
    if (!catalogReceiptCurrentV1(repoRoot,outDir,registryCatalogInputView(repoRoot,TAXONOMY))) stale.push(CATALOG_RECEIPT_FILE);
    if (stale.length) throw new Error(`Generated registry output is stale: ${stale.join(", ")}`);
    console.log("plugin registry generated catalog bytes are fresh.");
  }
}


/** 🛡️ Renders the catalog in memory and byte-compares it against `🤖️generated/*` — never writes (a lint/verify step
 * must never let the auto-commit daemon land regenerated files) — then runs the playground, taxonomy-tree, package
 * discovery and descriptor gates, so one `check` covers every artifact `generate` produces. */
export class CheckScript extends BundleScript {
  readonly publication: CatalogPublicationV1;
  constructor(root:string,repoRoot:string,invocation:ScriptInvocation,publication:CatalogPublicationV1=parseCatalogPublicationV1(neutralPublication)){super(root,repoRoot,invocation); this.publication=publication;}
  run(_segments: string[]): void {
    const repoRoot = this.repoRoot;
    const generatorContracts=Object.fromEntries(Object.entries(TAXONOMY.generatorContracts).filter(([,contract])=>contract.outputRoots.some(root=>root.path===this.publication.outputRoot)));
    const authorityProblems = Object.keys(generatorContracts).length ? validateGeneratorContractsAgainstWorkspace(repoRoot,TAXONOMY,new Set(Object.keys(generatorContracts))) : [];
    if (authorityProblems.length) throw new Error(authorityProblems.join("\n"));
    const { files, entries, playgrounds, frameworkPackages } = renderCatalogFiles(repoRoot, undefined, "refuse", this.publication);
    const outDir = join(repoRoot, this.publication.outputRoot);
    const expected = catalogOutputShape(files), actual = catalogOutputInventory(outDir);
    const stale = Object.entries(files)
      .filter(([name, content]) => !existsSync(join(outDir, name)) || readFileSync(join(outDir, name), "utf8") !== content)
      .map(([name]) => `generated/${name}`);
    stale.push(...catalogUnexpectedOutputPathsV1([...expected.directories, ...expected.files],[...actual.directories, ...actual.files]).map((path) => `generated/${path}`));
    if (!catalogReceiptCurrentV1(repoRoot,outDir,registryCatalogInputView(repoRoot,TAXONOMY))) stale.push(`generated/${CATALOG_RECEIPT_FILE}`);
    if (stale.length > 0) {
      console.error(`plugin registry catalog is stale: ${stale.join(", ")}`);
      console.error("run `repo run @semio-tech/plugin-registry:generate` to refresh.");
      process.exit(1);
    }
    const newContractPluginRoots = publicationPackageRootsV1(this.publication).length ? findNewContractPluginRoots(repoRoot).filter(row=>publicationPackageRootsV1(this.publication).some(root=>relative(repoRoot,row.pluginRoot).replaceAll("\\","/").startsWith(root+"/"))) : [];
    const hostPluginIds = new Set(entries.filter((entry) => entry.host !== undefined).map((entry) => entry.pluginId));
    const violations = [...validatePlaygroundRegistry(playgrounds, repoRoot, hostPluginIds), ...validatePlaygroundSessions(repoRoot, { entries, playgrounds })];
    if (violations.length > 0) {
      console.error("plugin registry catalog has playground validation errors:");
      for (const violation of violations) console.error(`  - ${violation}`);
      process.exit(1);
    }
    const taxonomyFindings = newContractPluginRoots.flatMap(({ pluginId, pluginRoot }) => validateTaxonomyTree(pluginRoot, pluginId));
    if (taxonomyFindings.length > 0) {
      const areaLabel = PLUGIN_AREAS.join(", ");
      if (PLUGIN_AREAS_STATE === "exempt") {
        console.warn(`plugin taxonomy tree findings (area(s) "${areaLabel}" is "${PLUGIN_AREAS_STATE}" — not failing the gate yet):`);
        for (const finding of taxonomyFindings) console.warn(`  - ${finding}`);
      } else {
        console.error(`plugin taxonomy tree violations (area(s) "${areaLabel}" is "${PLUGIN_AREAS_STATE}"):`);
        for (const finding of taxonomyFindings) console.error(`  - ${finding}`);
        process.exit(1);
      }
    }
    const discoveryProblems = publicationPackageRootsV1(this.publication).length ? discoverPackageProblems(repoRoot, TAXONOMY) : [];
    if (discoveryProblems.length > 0) {
      console.warn("package discovery problems:");
      for (const problem of discoveryProblems) console.warn(`  - [${problem.kind}] ${problem.message}`);
    }
    const descriptorResult = validateDescriptors(entries, repoRoot);
    if (descriptorResult.warnings.length > 0) {
      console.warn("descriptor gate warnings:");
      for (const warning of descriptorResult.warnings) console.warn(`  - ${warning}`);
    }
    if (descriptorResult.errors.length > 0) {
      console.error("descriptor gate violations:");
      for (const error of descriptorResult.errors) console.error(`  - ${error}`);
      process.exit(1);
    }
    console.log(`plugin registry catalog is fresh (${entries.length} plugin crates, ${playgrounds.length} playgrounds, ${frameworkPackages.length} framework packages).`);
  }
}

/** 📤️ Publishes only the exact output owned by an admitted caller publication. */
export function publishCatalogFilesV1(outDir:string,files:Readonly<Record<string,string>>):void{
    mkdirSync(outDir, { recursive: true });
    const expected = catalogOutputShape(files), actual = catalogOutputInventory(outDir);
    const expectedFiles = new Set(expected.files), expectedDirectories = new Set(expected.directories);
    for (const path of actual.files) if (!expectedFiles.has(path)) rmSync(join(outDir, path), { force: true });
    for (const path of actual.directories.sort((left, right) => right.split("/").length - left.split("/").length)) if (!expectedDirectories.has(path)) rmSync(join(outDir, path), { recursive: true, force: true });
    for (const path of expected.directories) mkdirSync(join(outDir, path), { recursive: true });
    withCatalogFileStagingV1(outDir, staging => {
      let index = 0;
      for (const [name, content] of Object.entries(files)) writeCatalogFileV1(join(outDir, name), content, staging, String(index++));
    });
}

/** 🔁️ Whether the catalog published at `outDir` is byte-identical to `files`: the same file set and the same content of every file, so a catalog generated before a manifest edit is stale by content and never by timestamp. */
export function catalogFilesCurrentV1(outDir:string,files:Readonly<Record<string,string>>):boolean{
    if(!existsSync(outDir))return false;
    const expected=catalogOutputShape(files).files,actual=catalogOutputInventory(outDir).files.filter(path=>path!==CATALOG_RECEIPT_FILE);
    if(expected.length!==actual.length||expected.some(path=>!actual.includes(path)))return false;
    for(const [name,content] of Object.entries(files)){try{if(readFileSync(join(outDir,name),"utf8")!==content)return false;}catch{return false;}}
    return true;
}

/** 🦀️ Publishes the schema-owned native receiver document from the caller's admitted inventory. */
export function emitNativeCatalogV1(entries:readonly DeployedRegistryEntryV1[],playgrounds:readonly PlaygroundEntry[]):string{
  const document={version:1,plugins:entries.map(row=>({pluginId:row.pluginId,cratePath:row.cratePath,wasmOut:row.wasmOut,role:row.role,extends:row.extends??null,capabilities:row.capabilities,activationEvents:row.activationEvents,host:row.host??null,...(row.tags?.length ? {tags:row.tags} : {}),...(row.dependsOn.length ? {dependsOn:row.dependsOn} : {})})),playgrounds:playgrounds.map(row=>({variant:row.variant,pluginId:row.pluginId,app:row.app??null,aliases:row.aliases}))};
  return JSON.stringify(readNativeCatalogV1(document),null,2)+"\n";
}
