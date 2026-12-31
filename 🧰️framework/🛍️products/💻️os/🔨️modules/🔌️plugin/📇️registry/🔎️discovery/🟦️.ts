import { readFileSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { runtimeParseTomlV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import { parseDevVariantPluginV1, type DevVariantPluginV1, type SelectedVariantPluginV1 } from "../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import { type AreaState } from "../../../../../🦑️repo/🔨️modules/📚️library/🔍️discovery/📜️taxonomy-contracts/🟦️.ts";
import { type DiscoveredPackage, declaredComponentKind } from "../../../../../🦑️repo/🔨️modules/📚️library/🔍️discovery/🪧️owner-markers/🟦️.ts";
import { type RegistryCatalogInputView } from "../../../../../🦑️repo/🔨️modules/📚️library/🔍️discovery/📇️registry-catalog-inputs/🟦️.ts";
import { canonicalPrimaryFilenameForKind, loadCatalogTaxonomy, registryCatalogInputView } from "../../../../../🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import { discoverCatalogPackages } from "../../../../../🦑️repo/🔨️modules/📚️library/🔍️discovery/🧲️registry-catalog-projection/🟦️.ts";
import { declaredComponentDeploymentDirectoryV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📇️catalog/🚚️deployment/🟦️.ts";
import { cargoDeclaredPackageSelectionsV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { decodeRegistryDescriptorV1, InvalidDescriptorError, REGISTRY_HOST_APP_CHANNEL_VERSION, StaleChannelDescriptorError } from "../🧬️schema/🟦️.ts";
import { closeProjectedPluginV1 } from "../📖️catalog-view/🟦️.ts";
import { hostedPlaygroundOwnerV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";



import { CATALOG_ID, COMPONENT_PACKAGE_ID, parseComponentSourceRowV1, parseCompiledComponentRowV1, parseDeployedRegistryEntryV1, parsePluginBuildTargetV1, type ComponentSourceOwnerV1, type CompiledComponentOwnerV1, type DeployedRegistryEntryV1, type PluginBuildTargetV1 } from "./🧬️schema/🟦️.ts";
export type { ComponentSourceOwnerV1, CompiledComponentOwnerV1, DeployedRegistryEntryV1, PluginBuildTargetV1, PluginHostMetadata } from "./🧬️schema/🟦️.ts";

export const COMPONENT_MANIFEST_MAX_BYTES = 64 * 1024;


/** 🧭️ Parses the one exact canonical component package identity without prefix inference. */
export function parseComponentPackageId(text: string, manifestPath: string): string {
  if (Buffer.byteLength(text) > COMPONENT_MANIFEST_MAX_BYTES) throw new Error(`${manifestPath} exceeds the 64 KiB component-contract boundary`);
  let inComponent = false;
  let componentSeen = false;
  let packageId: string | undefined;
  for (const sourceLine of text.split(/\r?\n/u)) {
    const line = sourceLine.trim();
    if (line.startsWith("[")) {
      inComponent = line === "[package.metadata.component]";
      if (inComponent) {
        if (componentSeen) throw new Error(`${manifestPath} repeats [package.metadata.component]`);
        componentSeen = true;
      }
      continue;
    }
    if (!inComponent || line === "" || line.startsWith("#")) continue;
    const separator = line.indexOf("=");
    if (separator < 0 || line.slice(0, separator).trim() !== "package") continue;
    if (packageId !== undefined) throw new Error(`${manifestPath} repeats the component package key`);
    const match = line.slice(separator + 1).trim().match(/^"([^"]+)"\s*(?:#.*)?$/u);
    if (!match) throw new Error(`${manifestPath} component package must be one quoted string`);
    packageId = match[1];
  }
  if (!componentSeen || !packageId) throw new Error(`missing [package.metadata.component].package in ${manifestPath}`);
  if (!COMPONENT_PACKAGE_ID.test(packageId)) throw new Error(`${manifestPath} component package must match semio:<lowercase-alnum-or-hyphen>`);
  return packageId;
}


//#region 🏛️DiscoveryContract
/** 🔣️ The one shared taxonomy vocabulary (`🦑️repo/📚️library`'s `🔣️taxonomy.json`), read once. Every
 * directory-name, manifest-filename, role and area literal this script used to hardcode as a path regex
 * now comes from here, so registry discovery can never drift from the root policy script's or the SDK
 * testkit's view of the same contract — see mechanism ticket
 * `26/08/06/MECHANISM-VOCABULARY-AND-DISCOVERY-LIBRARY`. */
export const TAXONOMY = loadCatalogTaxonomy();


/** 📄️ Resolves the taxonomy-ordered primary filename for consumers that require one component leaf. */
export function primaryFilenameForKind(kindId: string): string {
  return canonicalPrimaryFilenameForKind(kindId, TAXONOMY);
}


/** 🗺️ Every area root that may hold a plugin crate, cross-checked against `taxonomy.areas` at
 * load time so none of these literals can outlive a vocabulary rename. Membership across this array —
 * never equality against one hand-picked literal — is how every plugin-tree path test below decides
 * "is this under a plugin area"; its dedicated taxonomy-tree state decides whether findings warn or
 * fail (see `PLUGIN_AREAS_STATE`). */
export const PLUGIN_AREAS: readonly string[] = TAXONOMY.pluginAreas;

if (!Array.isArray(PLUGIN_AREAS) || PLUGIN_AREAS.length === 0) throw new Error(`📇️registry: 🔣️taxonomy.json must declare a non-empty "pluginAreas" array`);

for (const area of PLUGIN_AREAS) {
  if (!(area in TAXONOMY.areas)) throw new Error(`📇️registry: "${area}" is not a declared area in 🔣️taxonomy.json (${Object.keys(TAXONOMY.areas).join(", ")})`);
}


/** 🗺️ Merges every declared plugin area's `AreaState` to the most permissive member, so one
 * still-exempt area can never be silently masked by a sibling area that already reached `clean`. */
export function mergeAreaStates(states: readonly AreaState[]): AreaState {
  return states.includes("exempt") ? "exempt" : "clean";
}


/** 🌳️ Declared taxonomy-tree maturity across every plugin area, independent of the package-layout
 * maturity in `areas`. `exempt` ⇒ findings are warn-only; `clean` ⇒ they fail the gate. */
export const PLUGIN_AREAS_STATE: AreaState = mergeAreaStates(PLUGIN_AREAS.map((area) => { const state = TAXONOMY.areas[area]; if (state === undefined) throw new Error(`Undeclared plugin area ${area}`); return state; }));


/** 📚️ Artifact-scoped example data dir (`artifactChildDirs`, not owner root). */
export const EXAMPLES_DIRNAME = "📚️examples";

if (!TAXONOMY.artifactChildDirs.includes(EXAMPLES_DIRNAME)) {
  throw new Error(`📇️registry: "${EXAMPLES_DIRNAME}" must be listed in 🔣️taxonomy.json artifactChildDirs (${TAXONOMY.artifactChildDirs.join(", ")})`);
}

export const EXAMPLE_ASSETS_DIRNAME = TAXONOMY.exampleAssetsDirName ?? "🖼️assets";

export const EXAMPLE_TESTS_DIRNAME = TAXONOMY.exampleTestsDirName ?? "🧪️tests";

/** 📋️ Requires the exact taxonomy entry used by one exported registry constant. */
export function requiredRegistryEntryV1<T>(entries: Readonly<Record<string, T>>, key: string): T { const value = entries[key]; if (value === undefined) throw new Error(`Registry taxonomy entry required: ${key}`); return value; }

export const EXAMPLE_RUST_LEAF = primaryFilenameForKind(requiredRegistryEntryV1(TAXONOMY.exampleFileKinds, "🦀️rust"));

export const EXAMPLE_TS_LEAF = primaryFilenameForKind(requiredRegistryEntryV1(TAXONOMY.exampleFileKinds, "🟦️typescript"));

export const EXAMPLE_SLUG_RE = new RegExp(TAXONOMY.exampleSlugPattern ?? "^.+\uFE0F[a-z0-9]+(?:-[a-z0-9]+)*$", "u");

export const FORBIDDEN_EXAMPLE_PLURAL_DIRS = TAXONOMY.forbiddenExamplePluralDirs ?? [];

export const FORBIDDEN_EXAMPLE_SLUGS = new Set(TAXONOMY.forbiddenExampleSlugs ?? []);


/** ✅️ True when `name` is an emoji+VS16+kebab example slug (and not a forbidden placeholder). */
export function isExampleSlugName(name: string): boolean {
  return EXAMPLE_SLUG_RE.test(name) && !FORBIDDEN_EXAMPLE_SLUGS.has(name);
}


export const RUST_LANG = "🦀️rust";


/** 📦️ Discovers explicitly authored component protocols without inferring package ownership. */
export function discoverComponentPackages(repoRoot: string, packages: readonly DiscoveredPackage[] = discoverCatalogPackages(repoRoot, TAXONOMY), view?: RegistryCatalogInputView): DiscoveredPackage[] {
  return packages.filter((pkg) => pkg.lang === RUST_LANG && declaredComponentKind(view ? view.readText(pkg.manifestPath) : readFileSync(join(repoRoot, pkg.manifestPath), "utf8")) !== undefined);
}

//#endregion 🏛️DiscoveryContract

/** 🧭️ Every manifest that may contribute a row to the plugin catalog, via the shared package
 * discovery contract. The pre-Shape-V2 legacy sandwich shape this used to also admit was removed once
 * every declared plugin area reached `clean` — see `PLUGIN_AREAS_STATE`. */
export function findPluginCargoFiles(root: string, packages?: readonly DiscoveredPackage[], view?: RegistryCatalogInputView): string[] {
  return discoverComponentPackages(root, packages, view)
    .filter((pkg) => declaredComponentDeploymentDirectoryV1(view ? view.readText(pkg.manifestPath) : readFileSync(join(root, pkg.manifestPath), "utf8")) !== undefined)
    .map((pkg) => join(root, pkg.manifestPath))
    .sort();
}


/** 🔣️ Where a crate's static descriptor (`semio-plugin-describe`'s output) lives, relative
 * to its own Cargo.toml directory: two levels up (out of `📦️packages/🦀️rust`) into the crate's OWNER
 * root — sibling of the tracked `🛂️manifest.json`, with NO further `🤖️generated/` segment.
 *
 * 🐛️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (D0): this used to append `🤖️generated/`, by analogy
 * with `🎭️actor`'s generated TS bindings. But `🤖️generated/**` is globally gitignored, so a
 * descriptor written there can never survive a commit — and a descriptor's whole purpose is to be
 * the checked-in, static answer to "what does this package contribute" that the registry reads
 * WITHOUT instantiating any wasm. The analogy was to a directory holding regenerable build output;
 * a descriptor is a tracked artifact, so it inherits the opposite convention.
 *
 * Consequence while the paths disagreed: `plugin-registry:check` reported `🗒️note` as having no
 * descriptor while a real, fresh, committed one sat at the owner root and `descriptor_is_fresh()`
 * passed against it. The gate and the test were reading different files and both looked green.
 * `descriptor_is_fresh()` (`🔌️plugin/🦀️.rs`), the dev `📜️script.ts` build step, and every
 * plugin crate's own `📜️script.ts describe` command all use the owner root; this is the last leg. */
export const REGISTRY_INPUT_DISCOVERY = (() => { const contract = requiredRegistryEntryV1(TAXONOMY.generatorContracts, "plugin-registry").inputDiscovery; if (contract === undefined) throw new Error("Registry input discovery contract required"); return contract; })();
export const DESCRIPTOR_JSON_REL_PATH = REGISTRY_INPUT_DISCOVERY.descriptorRelativePath.split("/");


/** 🎬️ `kernel::ActivationEvent`'s default (externally tagged) serde JSON shape, decoded into
 * `📓️design-abi.md` §2's canonical dash-separated string form. Unit variant `OnStartupFinished`
 * serializes as the bare string `"onStartupFinished"`; every other variant as
 * `{ "<camelTag>": { ...fields } }`. */

function uniqueStrings(values: readonly string[]): string[] {
  return [...new Set(values)];
}

export function formatActivationEvent(raw: unknown): string | undefined {
  if (typeof raw === "string") {
    return raw === "onStartupFinished" ? "on-startup-finished" : undefined;
  }
  if (raw === null || typeof raw !== "object") return undefined;
  const entries = Object.entries(raw as Record<string, unknown>);
  const entry = entries[0];
  if (entries.length !== 1 || entry === undefined) return undefined;
  const [tag, body] = entry;
  const field = body !== null && typeof body === "object" ? (body as Record<string, unknown>) : {};
  switch (tag) {
    case "onCommand":
      return typeof field.id === "string" ? `on-command:${field.id}` : undefined;
    case "onViewVisible":
      return typeof field.id === "string" ? `on-view-visible:${field.id}` : undefined;
    case "onFileType":
      return typeof field.ext === "string" ? `on-file-type:${field.ext}` : undefined;
    case "onArtifactKind":
      return typeof field.kind === "string" ? `on-artifact-kind:${field.kind}` : undefined;
    case "onExtensionRequest":
      return typeof field.point === "string" ? `on-extension-request:${field.point}` : undefined;
    default:
      return undefined;
  }
}


export const ON_ARTIFACT_KIND_PREFIX = "on-artifact-kind:";


/** 🆕️ The catalog's twin of the kernel's `ON_ARTIFACT_CREATE_ACTIVATION_PREFIX`. */
export const ON_ARTIFACT_CREATE_PREFIX = "on-artifact-create:";


/** 🧺️ The surface kinds a descriptor can create: those of an app that is not a viewer and persists an artifact schema. */
export function descriptorCreatableArtifactKinds(descriptor: Record<string, unknown> | undefined): string[] {
  const manifest = descriptor?.manifest as Record<string, unknown> | undefined;
  const apps = Array.isArray(manifest?.apps) ? (manifest!.apps as { role?: unknown; io?: { artifactSchema?: unknown }; dialect?: unknown }[]) : [];
  return descriptorSurfaceArtifactKinds({ manifest: { apps: apps.filter((app) => app.role !== "viewer" && typeof app.io?.artifactSchema === "string" && app.io.artifactSchema !== "") } });
}


/** 🗂️ The artifact kinds a descriptor's own app surfaces declare — `manifest.apps[].dialect.artifactKind`,
 * deduped, first-seen order. This is the namespace an opening request speaks (`s.cad.cad@1/*` parses
 * to `s.cad.cad`), which is NOT the namespace a crate's hand-declared `ActivationEvent::OnArtifactKind`
 * uses (`3d.cad`, the `ArtifactKindSpec.id`). Both are declared by the same descriptor, so the catalog
 * carries both as `on-artifact-kind:` rows and a host can resolve an owner from either without having
 * loaded a single wasm module. */
export function descriptorSurfaceArtifactKinds(descriptor: Record<string, unknown> | undefined): string[] {
  const manifest = descriptor?.manifest as Record<string, unknown> | undefined;
  const apps = Array.isArray(manifest?.apps) ? (manifest!.apps as unknown[]) : [];
  const kinds: string[] = [];
  for (const app of apps) {
    const dialect = (app as { dialect?: unknown }).dialect as Record<string, unknown> | undefined;
    const kind = dialect?.artifactKind;
    if (typeof kind !== "string" || kind.trim() !== kind || kind === "" || kinds.includes(kind)) continue;
    kinds.push(kind);
  }
  return kinds;
}


/** 🎬️ Strips every `on-artifact-kind:` row a crate shares with one of its transitive `dependsOn`
 * crates, so exactly one catalog row claims each kind: the owner. This is the build-time twin of the
 * runtime `AppRouter.build` ownership rule ("dependency-first load order, first claim wins") — a
 * contributor that registers a surface on someone else's kind must declare that owner as a dependency
 * (`surface.contribution-not-permitted`), so the dependency edge is exactly what separates the two.
 * Kinds claimed by unrelated crates stay on both rows; the resolvers below then pick the first by
 * ascending `pluginId`, matching the router's own deterministic ordering. */
export function claimOwnedArtifactKinds<T extends CompiledComponentOwnerV1>(entries: readonly T[]): T[] {
  const byId = new Map(entries.map((entry) => [entry.pluginId, entry] as const));
  const kindsOf = (entry: CompiledComponentOwnerV1): Set<string> => new Set(entry.activationEvents.filter((event) => event.startsWith(ON_ARTIFACT_KIND_PREFIX)));
  const transitive = (entry: CompiledComponentOwnerV1): Set<string> => {
    const seen = new Set<string>();
    const claimed = new Set<string>();
    const pending = [...entry.dependsOn];
    while (pending.length > 0) {
      const id = pending.pop()!;
      if (id === entry.pluginId || seen.has(id)) continue;
      seen.add(id);
      const dependency = byId.get(id);
      if (!dependency) continue;
      for (const kind of kindsOf(dependency)) claimed.add(kind);
      pending.push(...dependency.dependsOn);
    }
    return claimed;
  };
  return entries.map((entry) => {
    const inherited = transitive(entry);
    const activationEvents = entry.activationEvents.filter((event) => !inherited.has(event));
    return activationEvents.length === entry.activationEvents.length ? entry : { ...entry, activationEvents };
  });
}


/** 🔣️ Requires the current descriptor at its authored producer root with no-follow ancestry. */
export function readDescriptorJson(repoRoot: string, cratePath: string, view: RegistryCatalogInputView = registryCatalogInputView(repoRoot, TAXONOMY)): Record<string, unknown> {
  const path = resolve(repoRoot, cratePath, ...DESCRIPTOR_JSON_REL_PATH);
  const inputPath = relative(repoRoot, path).replaceAll("\\", "/");
  if (isAbsolute(inputPath) || inputPath.split("/").some(part => !part || part === "." || part === "..")) throw new Error("Registry descriptor escapes the workspace");
  const parts = inputPath.split("/");
  for (let count = 1; count <= parts.length; count++) {
    const prefix = parts.slice(0, count).join("/");
    const kind = view.kind(prefix);
    if (count === parts.length && kind === null) throw new InvalidDescriptorError("descriptor file is missing", inputPath);
    if (kind !== (count === parts.length ? "file" : "directory")) throw new Error(`Registry descriptor requires present no-follow ancestry: ${prefix}`);
  }
  return decodeRegistryDescriptorV1(view.readBytes(inputPath), inputPath);
}


/** 📇️ Reads source identity and, when selected, its required compiled descriptor. */
export function parseComponentSourceOwnerV1(manifestPath: string, repoRoot: string, view?: RegistryCatalogInputView): ComponentSourceOwnerV1 {
  const text = view ? view.readText(relative(repoRoot, manifestPath).replaceAll("\\", "/")) : readFileSync(manifestPath, "utf8");
  return parseComponentSourceTextV1(text, manifestPath, repoRoot);
}
function parseComponentSourceTextV1(text: string, manifestPath: string, repoRoot: string, prototypeRole?: ComponentSourceOwnerV1["role"]): ComponentSourceOwnerV1 {
  const packageName = text.match(/^name = "([^"]+)"/m)?.[1];
  if (!packageName) throw new Error(`missing package name in ${manifestPath}`);
  const packageId = parseComponentPackageId(text, manifestPath);
  const pluginId = packageId.slice("semio:".length);
  const cratePath = relative(repoRoot, dirname(manifestPath)).replaceAll("\\", "/");
  const wasmOut = `${packageName.replace(/-/g, "_")}.wasm`;
  const directoryName = declaredComponentDeploymentDirectoryV1(text);
  const semioBlock = tomlBlocksAfterHeader(text.split("\n"), (line) => line === "[package.metadata.semio]")[0];
  const semioText = semioBlock?.join("\n") ?? "";
  const consumes = parseTomlStringArray(semioText, "consumes");
  const role = declaredComponentKind(text) ?? prototypeRole;
  if (!role) throw new Error("Missing authored component kind in " + manifestPath);
  const extendsHost = semioText.match(/^extends\s*=\s*"([^"]+)"/m)?.[1];
  const hostBlock = semioText.match(/^host\s*=\s*\{([^}]*)\}/m)?.[1];
  const landingAppId = hostBlock?.match(/landing\s*=\s*"([^"]+)"/)?.[1];
  const hostAppId = hostBlock?.match(/shell\s*=\s*"([^"]+)"/)?.[1];
  const host = landingAppId && hostAppId ? { landingAppId, hostAppId } : undefined;
  const declaredDependsOnIds = parseSemioDependsOnIds(semioText, pluginId, manifestPath);
  const dependsOn = extendsHost ? [extendsHost, ...declaredDependsOnIds.filter((id) => id !== extendsHost)] : declaredDependsOnIds;

  return parseComponentSourceRowV1({ pluginId, packageId, cratePath, packageName, wasmOut,
    ...(directoryName === undefined ? {} : { directoryName }), role, consumes, dependsOn,
    ...(extendsHost ? { extends: extendsHost } : {}), ...(host ? { host } : {}) });
}

/** 🧪️ Binds a non-discovered alternate crate to its exact discovered production component. */
export function parseVariantComponentSourceOwnerV1(manifestPath: string, repoRoot: string, value: DevVariantPluginV1 & Partial<SelectedVariantPluginV1>): ComponentSourceOwnerV1 {
  const { variants: _variants, apps: _apps, ...plugin } = value, selected = parseDevVariantPluginV1(plugin), root = resolve(repoRoot), manifest = resolve(root, selected.manifest);
  if (resolve(manifestPath) !== manifest || realpathSync(manifest) !== resolve(realpathSync(root), selected.manifest)) throw Error("Exact captured variant manifest required");
  const text = readFileSync(manifest, "utf8"), parsed: any = runtimeParseTomlV1(text);
  if (declaredComponentKind(text) !== undefined || parsed.package?.name !== selected.alternatePackage || parsed.package?.metadata?.component?.package !== selected.componentPackageId || typeof parsed.package?.workspace !== "string" || !parsed.lib?.["crate-type"]?.includes("cdylib") || selected.outputName !== selected.alternatePackage.replace(/-/g, "_") + ".wasm") throw Error("Exact non-discovered variant package required");
  const [productionMember, alternateMember] = cargoDeclaredPackageSelectionsV1(root, manifest, [selected.productionPackage, selected.alternatePackage]) ?? [];
  if (!productionMember || !alternateMember || resolve(root, alternateMember.manifest) !== manifest) throw Error("Exact production component owner required");
  const production = parseComponentSourceOwnerV1(resolve(root, productionMember.manifest), root);
  if (!production.directoryName || production.packageName !== selected.productionPackage || production.pluginId !== selected.pluginId || production.packageId !== selected.componentPackageId) throw Error("Exact production component owner required");
  const alternate = parseComponentSourceTextV1(text, manifest, root, production.role);
  if (!isDeepStrictEqual([...alternate.dependsOn].sort(), [...selected.dependencies].sort()) || selected.dependencies.some(id => !production.dependsOn.includes(id))) throw Error("Variant component dependencies differ from its declaration");
  if (!isDeepStrictEqual({...alternate, cratePath:production.cratePath, packageName:production.packageName, wasmOut:production.wasmOut, dependsOn:production.dependsOn}, production)) throw Error("Variant component contract differs from production");
  return alternate;
}

/** ⏳️ The activation events a crate AUTHORS in `[package.metadata.semio].activates-on` (`on-node-kind:brep`): catalog-level events a
 * plugin has no descriptor-declared WIT event for, merged with the descriptor's own events into one `activationEvents` column.
 * A non-empty list defers the plugin to on-demand activation instead of the boot closure. */
export function parseSemioActivatesOn(semioText: string, manifestPath: string): string[] {
  const events = parseTomlStringArray(semioText, "activates-on");
  for (const event of events) if (!/^on-[a-z-]+:[^\s\u0000-\u001f\u007f]+$/u.test(event)) throw new Error(`${manifestPath} metadata.semio.activates-on holds the malformed activation event ${JSON.stringify(event)}`);
  if (new Set(events).size !== events.length) throw new Error(`${manifestPath} metadata.semio.activates-on repeats an activation event`);
  return events;
}

/** 🛂️Reads a compiled descriptor only after admitting its exact source identity. */
export function parseCompiledComponentOwnerV1(manifestPath: string, repoRoot: string, view?: RegistryCatalogInputView): CompiledComponentOwnerV1 {
  const source = parseComponentSourceOwnerV1(manifestPath, repoRoot, view);
  const descriptor = readDescriptorJson(repoRoot, source.cratePath, view);
  const manifestText = view ? view.readText(relative(repoRoot, manifestPath).replaceAll("\\", "/")) : readFileSync(manifestPath, "utf8");
  const authoredBlock = tomlBlocksAfterHeader(manifestText.split("\n"), (line) => line === "[package.metadata.semio]")[0];
  return compiledComponentFromDescriptorV1(source, descriptor, parseSemioActivatesOn(authoredBlock?.join("\n") ?? "", manifestPath), manifestPath);
}

/** 🧩 Projects an admitted compiled descriptor against its captured component source. */
export function compiledComponentFromDescriptorV1(source: ComponentSourceOwnerV1, descriptor: Record<string, unknown>, authoredEvents: readonly string[], manifestPath: string): CompiledComponentOwnerV1 {
  const manifest = descriptor.manifest as { pluginId?: string; tags?: unknown } | undefined;
  if (descriptor.role !== source.role || descriptor.packageId !== source.packageId || manifest?.pluginId !== source.pluginId) throw Error("Compiled descriptor differs from its authored component identity in " + manifestPath);
  const requests = Array.isArray(descriptor.capabilityRequests) ? descriptor.capabilityRequests : [];
  const capabilities = uniqueStrings(requests.map((row) => row.id).filter((id): id is string => typeof id === "string"));
  const contributions = descriptor.contributions as Record<string, unknown> | undefined;
  const topics = Array.isArray(contributions?.topicContributions) ? contributions.topicContributions : [];
  const contributes = uniqueStrings(topics.map((row) => row.topic).filter((topic): topic is string => typeof topic === "string"));
  const events = Array.isArray(descriptor.activationEvents) ? descriptor.activationEvents : [];
  const activationEvents = uniqueStrings([...events.map(formatActivationEvent).filter((event): event is string => event !== undefined), ...descriptorSurfaceArtifactKinds(descriptor).map(kind => ON_ARTIFACT_KIND_PREFIX + kind), ...descriptorCreatableArtifactKinds(descriptor).map(kind => ON_ARTIFACT_CREATE_PREFIX + kind), ...authoredEvents]);
  const points = Array.isArray(descriptor.extensionPoints) ? descriptor.extensionPoints : [];
  const extensionPoints = uniqueStrings(points.map((row) => row.id).filter((id): id is string => typeof id === "string"));
  const executionMode = typeof descriptor.execution === "string" ? descriptor.execution : undefined;
  return parseCompiledComponentRowV1({...source, capabilities, contributes, activationEvents, extensionPoints, ...(manifest.tags === undefined ? {} : { tags: manifest.tags }), ...(executionMode ? {executionMode} : {})});
}



/** 🚀️ Reads authored component identities and deployment names without compiled admission. */
export function generateComponentSourceRegistry(repoRoot = findWorkspaceRoot(), options: GeneratePluginRegistryOptions = {}): ComponentSourceOwnerV1[] {
  const paths = findPluginCargoFiles(repoRoot, options.packages, options.view);
  return paths.map(path => parseComponentSourceOwnerV1(path, repoRoot, options.view)).sort((a,b) => a.pluginId.localeCompare(b.pluginId));
}

/** 🔨️ Every discovered plugin crate that declares a deployment directory, whatever the state of its descriptor.
 * Builds take their targets from here, never from the deployed rows: a stale-channel or stale-dependency descriptor
 * is exactly what a build must refresh, while deployment keeps refusing it through [[generatePluginRegistryReport]]. */
export function discoverPluginBuildTargets(repoRoot = findWorkspaceRoot(), options: Pick<GeneratePluginRegistryOptions, "packages" | "view"> = {}): PluginBuildTargetV1[] {
  const paths = findPluginCargoFiles(repoRoot, options.packages ?? (options.view ? discoverCatalogPackages(repoRoot, TAXONOMY, options.view) : undefined), options.view);
  return paths.map((path) => parsePluginBuildTargetV1(parseComponentSourceOwnerV1(path, repoRoot, options.view))).sort((a, b) => a.pluginId.localeCompare(b.pluginId));
}


/** 📇️ The deployed catalog rows; refuses every stale-channel descriptor unless `staleChannel: "exclude"` withholds it. */
export function generatePluginRegistry(repoRoot = findWorkspaceRoot(), options: GeneratePluginRegistryOptions = {}): DeployedRegistryEntryV1[] {
  return generatePluginRegistryReport(repoRoot, options).entries;
}


/** 🩺️ The deployed catalog rows plus every plugin withheld because its descriptor, or a runtime dependency's, speaks another app channel. */
export function generatePluginRegistryReport(repoRoot = findWorkspaceRoot(), options: GeneratePluginRegistryOptions = {}): PluginRegistryReportV1 {
  const filterPlaygroundPlugin = options.filterPlaygroundPlugin;
  const filterIds = filterPlaygroundPlugin && !isHostPluginFilter(filterPlaygroundPlugin) ? resolveRegistryPluginIdsForFilter(filterPlaygroundPlugin) : undefined;
  const candidates = filterIds ? findPluginCargoPathsForIds(repoRoot, filterIds) : findPluginCargoFiles(repoRoot, options.packages ?? (options.view ? discoverCatalogPackages(repoRoot, TAXONOMY, options.view) : undefined), options.view);
  const selected = options.selectedPluginIds && new Set(options.selectedPluginIds);
  if (selected && selected.size !== options.selectedPluginIds?.length) throw new Error("Unique selected catalog owners required");
  const found = new Set<string>();
  const manifestPaths = selected ? candidates.filter(path => {
    const { pluginId } = parseComponentSourceOwnerV1(path, repoRoot, options.view);
    if (!selected.has(pluginId)) return false;
    if (found.has(pluginId)) throw new Error(`Multiple authored catalog owners for ${pluginId}`);
    found.add(pluginId);
    return true;
  }) : candidates;
  if (selected && found.size !== selected.size) throw new Error("Every selected catalog owner must exist");
  const admitted: DeployedRegistryEntryV1[] = [];
  const diagnostics: RegistryChannelDiagnosticV1[] = [];
  for (const path of manifestPaths) {
    try {
      admitted.push(parseDeployedRegistryEntryV1(parseCompiledComponentOwnerV1(path, repoRoot, options.view)));
    } catch (error) {
      if (!(error instanceof StaleChannelDescriptorError) && !(error instanceof InvalidDescriptorError)) throw error;
      const { pluginId, cratePath } = parseComponentSourceOwnerV1(path, repoRoot, options.view);
      diagnostics.push(error instanceof StaleChannelDescriptorError ? { code: "stale-channel", pluginId, cratePath, descriptorChannel: error.descriptorChannel, hostChannel: error.hostChannel } : { code: "invalid-descriptor", pluginId, cratePath, detail: error.detail });
    }
  }
  if (diagnostics.length && options.staleChannel !== "exclude") throw new Error(`stale-channel descriptors refused (host app channel ${REGISTRY_HOST_APP_CHANNEL_VERSION}): ${diagnostics.map((row) => `${row.pluginId} (${row.cratePath})${row.code === "invalid-descriptor" ? `: ${row.detail}` : ""}`).join(", ")}`);
  const withheld = new Set(diagnostics.map((row) => row.pluginId));
  let entries = admitted;
  for (let changed = true; changed;) {
    changed = false;
    const kept: DeployedRegistryEntryV1[] = [];
    for (const entry of entries) {
      const dependency = entry.dependsOn.find((id) => withheld.has(id));
      if (dependency === undefined) { kept.push(entry); continue; }
      withheld.add(entry.pluginId);
      diagnostics.push({ code: "stale-channel-dependency", pluginId: entry.pluginId, cratePath: entry.cratePath, dependency });
      changed = true;
    }
    entries = kept;
  }
  entries.sort((a, b) => a.pluginId.localeCompare(b.pluginId));
  diagnostics.sort((a, b) => a.pluginId.localeCompare(b.pluginId));
  return { entries: claimOwnedArtifactKinds(entries), diagnostics };
}


/** 🧾️ Admits the generated withheld-plugin diagnostics file without inferring missing members. */
export function parseRegistryChannelDiagnosticsV1(text: string): readonly RegistryChannelDiagnosticV1[] {
  const rows: unknown = JSON.parse(text);
  if (!Array.isArray(rows)) throw new Error(`${REGISTRY_DIAGNOSTICS_FILE} must be an array`);
  return rows.map((row) => {
    const value = row as Record<string, unknown>;
    if (typeof value.pluginId !== "string" || typeof value.cratePath !== "string") throw new Error(`${REGISTRY_DIAGNOSTICS_FILE} row lacks its plugin identity`);
    if (value.code === "stale-channel" && typeof value.hostChannel === "number" && Object.keys(value).length === 5) return value as RegistryChannelDiagnosticV1;
    if (value.code === "invalid-descriptor" && typeof value.detail === "string" && Object.keys(value).length === 4) return value as RegistryChannelDiagnosticV1;
    if (value.code === "stale-channel-dependency" && typeof value.dependency === "string" && Object.keys(value).length === 4) return value as RegistryChannelDiagnosticV1;
    throw new Error(`${REGISTRY_DIAGNOSTICS_FILE} row has an undeclared shape`);
  });
}



export function tomlBlocksAfterHeader(lines: readonly string[], headerTest: (line: string) => boolean): string[][] {
  const blocks: string[][] = [];
  let body: string[] | undefined;
  for (const line of lines) {
    const trimmed = line.trim();
    if (trimmed.startsWith("[")) body = undefined;
    if (headerTest(trimmed)) { body = []; blocks.push(body); }
    else body?.push(line);
  }
  return blocks;
}



export function parseTomlStringArray(block: string, key: string): string[] {
  const match = block.match(new RegExp(`^${key}\\s*=\\s*\\[([^\\]]*)\\]`, "m"));
  const body = match?.[1];
  if (body === undefined) return [];
  return [...body.matchAll(/"([^"]*)"/g)].map((m) => { const value = m[1]; if (value === undefined) throw new Error("TOML string array capture required"); return value; });
}



/**
 * 🔗️ The runtime actor dependencies one crate DECLARES, read from
 * `[package.metadata.semio].depends-on` — the same plugin-id set its builder passes to
 * `.depends_on(id, VersionPin)` (`🔌️plugin/🦀️.rs`), kept in the Cargo manifest as well because the
 * registry is generated BEFORE any wasm build and therefore cannot read the descriptor a build
 * emits. Mirrors the root policy script's `policySemioMetadataDependsOnIds` so the derived catalog
 * and the `plugin-dependency/parity` gate can never read two different dependency sets.
 *
 * A Cargo `[dependencies]` line on `semio-s-plugin-<id>` is deliberately NOT a source here: it is a
 * build-time rlib link (codecs, schema types, shared geometry called in-process) and says nothing
 * about needing that plugin's own actor loaded. Deriving the load graph from it made every crate
 * that links `stdio`'s codecs pull `stdio` into the browser's load set — and cascade-fail with it —
 * and minted phantom ids for linked sub-crates that are not plugins at all (`draw-fsm`,
 * `imperative-control`). `extends` supplies an extension's host edge and is prepended by
 * {@link parseComponentSourceOwnerV1}, so an extension never repeats its host here.
 */
export function parseSemioDependsOnIds(semioText: string, ownId: string, manifestPath: string): string[] {
  const ids = parseTomlStringArray(semioText, "depends-on");
  for (const id of ids) {
    if (!CATALOG_ID.test(id)) throw new Error(`${manifestPath} metadata.semio.depends-on holds the malformed plugin id ${JSON.stringify(id)}`);
    if (id === ownId) throw new Error(`${manifestPath} metadata.semio.depends-on names its own plugin id`);
  }
  if (new Set(ids).size !== ids.length) throw new Error(`${manifestPath} metadata.semio.depends-on repeats a plugin id`);
  return ids;
}



//#endregion

export type GeneratePluginRegistryOptions = {
  readonly filterPlaygroundPlugin?: string;
  readonly selectedPluginIds?: readonly string[];
  readonly packages?: readonly DiscoveredPackage[];
  readonly view?: RegistryCatalogInputView;
  /** 🕰️ `exclude` (dev `generate` only) withholds stale-channel plugins with a diagnostic; every release gate keeps the refusing default. */
  readonly staleChannel?: "refuse" | "exclude";
};

/** 🩺️ One plugin the dev catalog withholds until it is re-described against the host app channel and descriptor contract. */
export type RegistryChannelDiagnosticV1 = Readonly<
  | { code: "stale-channel"; pluginId: string; cratePath: string; descriptorChannel: unknown; hostChannel: number }
  | { code: "invalid-descriptor"; pluginId: string; cratePath: string; detail: string }
  | { code: "stale-channel-dependency"; pluginId: string; cratePath: string; dependency: string }
>;

/** 📋️ The offered catalog rows and the withheld plugins of one generation. */
export type PluginRegistryReportV1 = Readonly<{ entries: DeployedRegistryEntryV1[]; diagnostics: RegistryChannelDiagnosticV1[] }>;

/** 📄️ The generated catalog member carrying every withheld-plugin diagnostic. */
export const REGISTRY_DIAGNOSTICS_FILE = "🩺️diagnostics.json";



/** 🎮️ The owning plugin id and the app scope of the playground row a variant/alias names, or
 * `undefined` for a filter that names no playground row. A row carrying `app` boots that ONE artifact
 * app; a row without one boots its crate's default session (the OS shell, for the host crate). */
export function resolvePlaygroundFilterRow(pluginFilter: string, repoRoot = findWorkspaceRoot()): { readonly pluginId: string; readonly app?: string; readonly guests?: readonly string[] } | undefined {
  for (const manifestPath of findPluginCargoFiles(repoRoot)) {
    const text = readFileSync(manifestPath, "utf8");
    const componentPackage = parseComponentPackageId(text, manifestPath).slice("semio:".length);
    for (const block of tomlBlocksAfterHeader(text.split("\n"), (line) => line === "[[package.metadata.semio.playground]]")) {
      const body = block.join("\n");
      const variant = body.match(/^variant\s*=\s*"([^"]+)"/m)?.[1];
      if (!variant) continue;
      const aliases = parseTomlStringArray(body, "aliases");
      const app = body.match(/^app\s*=\s*"([^"]+)"/m)?.[1];
      if (variant === pluginFilter || aliases.includes(pluginFilter)) return { ...hostedPlaygroundOwnerV1(runtimeParseTomlV1(body) as Record<string, unknown>, componentPackage), ...(app ? { app } : {}) };
    }
  }
  return undefined;
}


/** 🎯️ Resolves a playground variant/alias or bare plugin id to its wasm registry plugin id. */
export function resolveRegistryPluginIdForFilter(pluginFilter: string, repoRoot = findWorkspaceRoot()): string {
  return resolvePlaygroundFilterRow(pluginFilter, repoRoot)?.pluginId ?? pluginFilter;
}



export function pluginEntryHasHost(pluginId: string, repoRoot: string): boolean {
  for (const manifestPath of findPluginCargoFiles(repoRoot)) {
    const entry = parseComponentSourceOwnerV1(manifestPath, repoRoot);
    if (entry.pluginId === pluginId) return entry.host !== undefined;
  }
  return false;
}



/** 🏠️ True when the filter boots the host SESSION: a playground row of the crate that declares
 * `[package.metadata.semio].host` AND names no `app`. The host crate also ships ordinary artifact apps
 * (`🪐️space`'s Home and Space); a row naming one of them is a single-app playground like any other. */
export function isHostPluginFilter(pluginFilter?: string, repoRoot = findWorkspaceRoot()): boolean {
  if (!pluginFilter) return true;
  const row = resolvePlaygroundFilterRow(pluginFilter, repoRoot);
  if (row?.app !== undefined || row?.guests !== undefined) return false;
  return pluginEntryHasHost(row?.pluginId ?? pluginFilter, repoRoot);
}



/** 🎯️ Resolves aliases and runtime dependencies within the supplied catalog, or discovers an omitted catalog. */
export function resolveRegistryPluginIdsForFilter(filterPlaygroundPlugin: string, allEntries: readonly ComponentSourceOwnerV1[] = generateComponentSourceRegistry(findWorkspaceRoot()), playgrounds?: readonly { readonly variant: string; readonly aliases: readonly string[]; readonly pluginId: string; readonly app?: string; readonly guests?: readonly string[] }[]): readonly string[] {
  const variantRow = playgrounds?.find((p) => p.variant === filterPlaygroundPlugin || p.aliases.includes(filterPlaygroundPlugin)) ?? (playgrounds === undefined ? resolvePlaygroundFilterRow(filterPlaygroundPlugin) : undefined);
  return closeProjectedPluginV1(filterPlaygroundPlugin, allEntries, variantRow);
}



export function findPluginCargoPathsForIds(repoRoot: string, pluginIds: readonly string[]): string[] {
  const idSet = new Set(pluginIds);
  return findPluginCargoFiles(repoRoot).filter((path) => {
    const entry = parseComponentSourceOwnerV1(path, repoRoot);
    return idSet.has(entry.pluginId);
  });
}
