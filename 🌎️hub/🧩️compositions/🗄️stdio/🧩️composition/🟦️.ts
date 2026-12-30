import {fileURLToPath} from "node:url";
import { observeCargoPreparationSourceV1, observeCargoPreparationInputV1, observeCargoPreparationOutputV1 } from "@semio-tech/process/native-build";
/** 🏗️ Publishes the concrete Stdio composition from present artifact-owned contributions. */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { deflateRawSync } from "node:zlib";
import { admitCompositionContributionV1, selectCompositionContributionsV1, resolveCompositionNativeFactoriesV1, resolveCompositionOpenTargetsV1, projectCompositionNativeProviderV1, type CompositionOwnedNativeReceiptV1, type CompositionContributionV1, type CompositionAppV1 } from "./📋️contract/🟦️.ts";
import { validateNativeOwnership } from "./📋️contract/🏠️native-ownership/🟦️.ts";

type AppPartitionV1 = { root: string; enum: string; variants: string[] };
type RuntimeShardV1 = AppPartitionV1 & { appLibraries?: AppPartitionV1[] };
type OwnerV1 = { id: string; tags: string[]; root: string; enum: string; label: { en: string; de: string }; main: boolean; shards: RuntimeShardV1[]; appLibraries?: AppPartitionV1[] };
type InputV1 = { directory: string; manifest: string; contribution: CompositionContributionV1; observed: Map<string, string>; nativeReceipts: CompositionOwnedNativeReceiptV1[] };
const boundary = 4 * 1024 * 1024;
/** 📇️ The full artifact catalog crate's manifest, whose dependency region the composition publishes. */
export const CATALOG_MANIFEST = "🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml";
/** 🏭️ The mutation bridge crate's manifest, whose dependency region names every package a mutation descriptor lives in. */
export const BRIDGE_MANIFEST = "🏭️bridge/📦️packages/🦀️rust/Cargo.toml";
/** 🧩️ The catalog owner's component crate manifest: its deployment identity, playgrounds and artifact source authority. */
export const COMPONENT_MANIFEST = "🧩️component/📦️packages/🦀️rust/Cargo.toml";

function physical(root: string, path: string, file = true): string {
  const absolute = resolve(root, path), local = relative(root, absolute);
  if (local.startsWith(".." + sep) || local === "..") throw new Error(`Composition input escapes its owner: ${path}`);
  let current = root;
  for (const part of local.split(sep)) {
    current = resolve(current, part);
    if (lstatSync(current).isSymbolicLink()) throw new Error(`Composition input follows a symlink: ${path}`);
  }
  const info = lstatSync(absolute);
  if (file ? !info.isFile() || info.size > boundary : !info.isDirectory()) throw new Error(`Composition input has an invalid physical shape: ${path}`);
  if(!file)observeCargoPreparationInputV1(absolute,"presence");return absolute;
}

function read(root: string, path: string): string {
  const absolute=physical(root,path),bytes=readFileSync(absolute);observeCargoPreparationInputV1(absolute,"file",bytes);return bytes.toString("utf8");
}

function owners(value: unknown): OwnerV1[] {
  const document = value as { schema: string; owners: OwnerV1[] };
  if (!document || Object.keys(document).sort().join(",") !== "owners,schema" || document.schema !== "semio.stdio.composition-owners/v1" || !Array.isArray(document.owners)) throw new Error("Invalid Stdio composition owner authority");
  for (const owner of document.owners) if (!owner || Object.keys(owner).sort().join(",") !== (owner.appLibraries !== undefined ? "appLibraries,enum,id,label,main,root,shards,tags" : "enum,id,label,main,root,shards,tags") || !/^[a-z][a-z0-9-]*$/.test(owner.id) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(owner.enum) || !owner.label || typeof owner.label !== "object" || Object.keys(owner.label).sort().join(",") !== "de,en" || typeof owner.label.en !== "string" || !owner.label.en.length || typeof owner.label.de !== "string" || !owner.label.de.length || typeof owner.main !== "boolean" || typeof owner.root !== "string" || owner.root.split("/").some((part) => !part || part === "." || part === "..") || !owner.root.endsWith("/🦀️.rs")) throw new Error("Invalid Stdio composition owner");
  for (const owner of document.owners) {
    if (!Array.isArray(owner.tags) || !owner.tags.includes("stdio") || new Set(owner.tags).size !== owner.tags.length || owner.tags.some(tag => typeof tag !== "string" || !/^[a-z0-9]+(-[a-z0-9]+)*$/u.test(tag))) throw new Error("Invalid Stdio composition tags");
  }
  for (const key of ["id", "root", "enum"] as const) if (new Set(document.owners.map((owner) => owner[key])).size !== document.owners.length) throw new Error(`Duplicate composition owner ${key}`);
  for (const owner of document.owners) {
    if (!Array.isArray(owner.shards) || (owner.main && !owner.appLibraries) || (owner.appLibraries !== undefined && (owner.shards.length !== 0 || !Array.isArray(owner.appLibraries) || !owner.appLibraries.length))) throw new Error("Invalid Stdio composition app partition authority");
    for (const shard of appPartitions(owner)) {
      validatePartition(shard, owner.appLibraries === undefined);
      if (shard.appLibraries !== undefined) {
        if (!Array.isArray(shard.appLibraries) || !shard.appLibraries.length) throw new Error("Invalid Stdio shard app libraries");
        for (const library of shard.appLibraries) {
          validatePartition(library, false);
          if (!library.root.startsWith(dirname(shard.root) + "/")) throw new Error("Stdio app library escapes its shard");
        }
        verifyPartitionCoverage(shard.variants, shard.appLibraries, shard.enum);
      }
    }
  }
  const partitions = document.owners.flatMap(appPartitions).flatMap((shard) => [shard, ...(shard.appLibraries ?? [])]);
  for (const key of ["root", "enum"] as const) if (new Set([...document.owners, ...partitions].map((entry) => entry[key])).size !== document.owners.length + partitions.length) throw new Error(`Duplicate composition app partition ${key}`);
  if (document.owners.filter((owner) => owner.main).length !== 1) throw new Error("Stdio composition requires one authored catalog owner");
  return document.owners;
}

/** 🛂️ Validates an authored app partition before using its paths and Rust names. */
function validatePartition(partition: RuntimeShardV1, shard: boolean): void {
  const identifier = /^[A-Za-z_][A-Za-z0-9_]*$/;
  const keys = partition && Object.keys(partition).sort().join(",");
  if (!partition || (keys !== "enum,root,variants" && !(shard && keys === "appLibraries,enum,root,variants")) || !identifier.test(partition.enum) || typeof partition.root !== "string" || partition.root.split("/").some((part) => !part || part === "." || part === "..") || !partition.root.endsWith("/🦀️.rs") || !Array.isArray(partition.variants) || !partition.variants.length || partition.variants.some((variant) => typeof variant !== "string" || !identifier.test(variant))) throw new Error("Invalid Stdio composition app partition");
}

/** 🧮️ Checks that a partition grouping owns every declared variant exactly once. */
function verifyPartitionCoverage(variants: string[], partitions: AppPartitionV1[], owner: string): void {
  const declared = partitions.flatMap((partition) => partition.variants);
  if (declared.length !== variants.length || new Set(declared).size !== declared.length || variants.some((variant) => !declared.includes(variant))) throw new Error(`Composition app partitions of ${owner} must cover its apps exactly`);
}

/** 🧱️ Selects linked app libraries for the catalog owner and deployable shards for other owners. */
function appPartitions(owner: OwnerV1): RuntimeShardV1[] {
  return owner.appLibraries ?? owner.shards;
}

/** 🧵️ The runtime app type one contributed app closes over. */
function appType(app: CompositionAppV1): string {
  return `VcsArtifactApp<${app.role === "editor" ? "EditorApp" : "ViewerApp"}<${app.type}>>`;
}

/** 🗂️ The owner's apps in contribution order, optionally only those one shard declares. */
function ownerApps(owner: OwnerV1, rows: CompositionContributionV1[], shard?: AppPartitionV1): CompositionAppV1[] {
  return rows.flatMap((row) => row.apps.filter((app) => app.owner === owner.id && (!shard || shard.variants.includes(app.variant)))).sort((a, b) => a.order - b.order);
}

/** ✍️ The registrations of `apps`, each with its owner mutation roster when it declares one. */
function registrationSource(apps: CompositionAppV1[]): string {
  return apps.map((app) => `    builder = builder.${app.role}::<${app.type}>(${app.factory}());${app.mutationRoster ? `\n    builder = builder.${app.role}_mutation_roster::<${app.type}>();` : ""}`).join("\n");
}

/** 🐍️ The snake case Rust name of an app variant. */
function snake(name: string): string {
  return name.replace(/([a-z0-9])([A-Z])/gu, "$1_$2").toLowerCase();
}

/** 🪪️ The registrations of `apps` that a catalog owner adds through its apps' registration crates, each with its owner mutation roster when it declares one: the plugin crate then never instantiates the instance runtime of an app. */
function registeredSource(apps: CompositionAppV1[], partitions: AppPartitionV1[], registrationCrates: ReadonlyMap<string, string>): string {
  return apps.map((app) => {
    const crate = registrationCrates.get(partitions.find((partition) => partition.variants.includes(app.variant))!.root)!;
    return `    builder = builder.registered::<${crate}::${app.variant}Create>(${crate}::${snake(app.variant)}_registration());${app.mutationRoster ? `\n    builder = builder.${app.role}_mutation_roster::<${app.type}>();` : ""}`;
  }).join("\n");
}

/** 🪪️ The registration crate of one linked app library: per app its plugin-independent builder registration and the marker that builds its instances, compiled apart from the library's dispatch enum. */
function registrationLibrarySource(library: AppPartitionV1, apps: CompositionAppV1[], libraryCrate: string): string {
  const items = apps.map((app) => `/// 🧳️ The ${app.role} registration of \`${app.variant}\`, added to the plugin through [\`semio_plugin::PluginBuilder::registered\`].\npub fn ${snake(app.variant)}_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {\n    semio_plugin::plugin_app_close_prelude::${app.role}_registration::<${app.type}>(${app.factory}())\n}\n\n/// 🏭️ Builds the instances of \`${app.variant}\`.\npub struct ${app.variant}Create;\n\nimpl semio_plugin::plugin_app_close_prelude::AppCreate for ${app.variant}Create {\n    type App = ${libraryCrate}::${library.enum};\n    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {\n        semio_plugin::plugin_app_close_prelude::${app.role}_instance::<${app.type}, Self::App>(def, actor, mounted_policy, identity)\n    }\n}\n`).join("\n");
  return `//! 🪪️ The registration of the apps of \`${library.enum}\`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.\n\n${items}`;
}

/** 🏠️ The runtime catalog topic a host publishes for the artifacts whose definition the catalog owner assembles alone. */
function hostedCatalogSource(owner: OwnerV1, hosted: CompositionContributionV1[]): string {
  const runtime = hosted.filter((row) => row.runtimeHost === owner.id);
  if (!runtime.length) return "";
  const contributions = runtime.map((row) => `${(row.catalogPackage ?? row.package).replaceAll("-", "_")}::contribution()`).join(", ");
  return `\n    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for(${JSON.stringify(owner.id)}, ${JSON.stringify(`semio:${owner.id}`)}, &[${contributions}])?);`;
}

/** 🔌️ The owner's `plugin()` over the app enum `apps`: the plugin's identity, hosted artifacts, activations and capability request around
 * `registrations`, the same for the owner and for every one of its shard components, so each component describes the same plugin. */
function pluginSource(owner: OwnerV1, rows: CompositionContributionV1[], apps: string, registrations: string, doc: string): string {
  const hosted = rows.filter((row) => row.apps.some((app) => app.owner === owner.id));
  const crate = (row: CompositionContributionV1) => row.package.replaceAll("-", "_");
  const activations = hosted.map((row) => `    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: ${row.runtimeHost === undefined ? `${crate(row)}::artifact_kind().id` : `${crate(row)}::definition()?.identity().as_str().into()`} });`).join("\n");
  const nativeFactories = hosted.flatMap(row => {
    if (row.runtimeHost !== owner.id) return [];
    const ids = row.nativeFactories.filter(factory => factory.owner === owner.id).map(factory => JSON.stringify(factory.factoryId));
    if (!ids.length) return [];
    const runtimeCrate = (row.catalogPackage ?? row.package).replaceAll("-", "_");
    return [`    native_factories.extend(${runtimeCrate}::native_codecs().into_iter().filter(|factory| matches!(factory.id, ${ids.join(" | ")})));`];
  });
  const nativeKinds = nativeFactories.length ? [
    "    let mut native_factories = Vec::new();",
    ...nativeFactories,
    "    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }",
  ].join("\n") : "";
  if (owner.main) {
    const local = rows.filter(row => row.runtimeHost === undefined).map(row => `${(row.catalogPackage ?? row.package).replaceAll("-", "_")}::contribution()`).join(", ");
    return `/// ${doc}\npub fn plugin() -> Result<Plugin<${apps}>, PluginAssemblyError> {\n    let (definitions, catalog) = semio_hub_stdio_catalog_definition::prepared_assembly()?;\n    let registry = semio_s_artifact_stdio_contract::registry::ContributionRegistry::beside_prepared(vec![${local}], &definitions)?;\n    let plan = semio_s_plugin_stdio::AssemblyPlan::new(&registry, semio_s_plugin_stdio::AssemblyOwner { plugin_id: ${JSON.stringify(owner.id)}, package_id: semio_hub_stdio_catalog_definition::component_package_id()?, package_version: env!("CARGO_PKG_VERSION") })?;\n    build(plan, Some(definitions), catalog)\n}\n\nfn build(plan: semio_s_plugin_stdio::AssemblyPlan, definitions: Option<Vec<semio_plugin::ArtifactDefinition>>, catalog: semio_framework::TopicContribution) -> Result<Plugin<${apps}>, PluginAssemblyError> {\n    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, ${apps}>::new(${JSON.stringify(owner.id)}).label(semio_plugin::LocalizedLabel::native(${JSON.stringify(owner.label.en)}, ${JSON.stringify(owner.label.de)})).version(env!("CARGO_PKG_VERSION")).package_id(semio_hub_stdio_catalog_definition::component_package_id()?).schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).schema_documents("stdio", semio_hub_stdio_catalog_definition::CATALOG_SCHEMA_DOCUMENTS);\n    builder = match definitions { Some(definitions) => plan.apply_prepared(builder, definitions)?, None => plan.apply(builder) };\n${registrations}\n${activations}\n    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });\n    let mut plugin = builder.contributes_topic(catalog).try_build()?;\n    plugin.manifest.tags = vec![${owner.tags.map(tag => `${JSON.stringify(tag)}.into()`).join(", ")}];\n    Ok(plugin)\n}\n\n#[cfg(test)]\n#[path = "../🧪️tests/🧩️prepared-assembly/🦀️.rs"]\nmod tests;\n`;
  }
  const assembly = owner.main ? `    let registry = semio_hub_stdio_catalog::selected_registry()?;\n    let plan = semio_s_plugin_stdio::AssemblyPlan::new(&registry, semio_s_plugin_stdio::AssemblyOwner { plugin_id: ${JSON.stringify(owner.id)}, package_id: semio_hub_stdio_catalog::component_package_id()?, package_version: env!("CARGO_PKG_VERSION") })?;\n    let catalog = semio_hub_stdio_catalog::artifact_catalog_contribution(plan.assemblies())?;\n    builder = plan.apply(builder);` : hosted.map((row) => `    builder = builder.${row.runtimeHost === owner.id ? `runtime_host_artifact(${(row.catalogPackage ?? row.package).replaceAll("-", "_")}::assembly()?.into_runtime()?)` : `host_artifact(${(row.catalogPackage ?? row.package).replaceAll("-", "_")}::declaration(${crate(row)}::definition()?).map_err(PluginAssemblyError::definition)?)`};`).join("\n") + (nativeKinds ? `\n${nativeKinds}` : "") + hostedCatalogSource(owner, hosted);
  return `/// ${doc}\npub fn plugin() -> Result<Plugin<${apps}>, PluginAssemblyError> {\n    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, ${apps}>::new(${JSON.stringify(owner.id)}).label(semio_plugin::LocalizedLabel::native(${JSON.stringify(owner.label.en)}, ${JSON.stringify(owner.label.de)})).version(env!("CARGO_PKG_VERSION")).package_id(${owner.main ? "semio_hub_stdio_catalog::component_package_id()?" : JSON.stringify(`semio:${owner.id}`)}).schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS)${owner.main ? '.schema_documents("stdio", semio_hub_stdio_catalog::CATALOG_SCHEMA_DOCUMENTS)' : '.depends_on("stdio", semio_framework::tree_pin!())'};\n${assembly}\n${registrations}\n${activations}\n    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });\n    let mut plugin = ${owner.main ? "builder.contributes_topic(catalog)" : "builder"}.try_build()?;\n    plugin.manifest.tags = vec![${owner.tags.map(tag => `${JSON.stringify(tag)}.into()`).join(", ")}];\n    Ok(plugin)\n}\n`;
}

/** 🧩️ A shard's component registrations: the component the shard's crate names, then its apps. */
function shardRegistrationSource(owner: OwnerV1, shard: AppPartitionV1, rows: CompositionContributionV1[], component: string): string {
  return `    builder = builder.component(${JSON.stringify(component)});\n${registrationSource(ownerApps(owner, rows, shard))}`;
}

/** 🔗️ Builds a dispatcher through direct runtime apps or linked per-group dispatch libraries. */
function appDispatchSource(apps: CompositionAppV1[], partitions: AppPartitionV1[], crates: ReadonlyMap<string, string>, name: string) {
  const direct = apps.map((app) => `        ${app.variant}(${appType(app)}),`);
  const grouped = partitions.map((partition) => `        ${partition.enum}(${crates.get(partition.root)}::${partition.enum}),`);
  const conversions = partitions.flatMap((partition) => apps.filter((app) => partition.variants.includes(app.variant)).map((app) => `impl From<${appType(app)}> for ${name} {\n    fn from(app: ${appType(app)}) -> Self {\n        Self::${partition.enum}(app.into())\n    }\n}\n\n`)).join("");
  return { variants: (partitions.length ? grouped : direct).join("\n"), conversions };
}

/** 🧱️ One shard root: its apps close in their own crate, so every crate instantiates the app-generic runtime of only its own apps, and its
 * `plugin()` is the shard's deployable component of the owner's plugin (the component the shard's crate names, with its apps only). */
function shardSource(owner: OwnerV1, shard: RuntimeShardV1, rows: CompositionContributionV1[], component: string, crates: ReadonlyMap<string, string>): string {
  const { variants, conversions } = appDispatchSource(ownerApps(owner, rows, shard), shard.appLibraries ?? [], crates, shard.enum);
  return `//! 🧱️ One runtime shard of \`${owner.id}\`: its declared apps close in their own crate, so this crate alone instantiates their app-generic runtime.\n\n#![recursion_limit = \"256\"]\n\nuse semio_plugin::__semio_dispatch_PluginApp;\nuse semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};\nuse semio_plugin::plugin_app_close_prelude::*;\nuse semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};\n\nsemio_framework_dispatch_macros::dyn_enum_close! {\n    /// 🗃️ The owner-authored runtime apps of this shard.\n    pub enum ${shard.enum}: PluginApp {\n${variants}\n    }\n}\n\n${conversions}${pluginSource(owner, rows, shard.enum, shardRegistrationSource(owner, shard, rows, component), `🧩️ Builds the \`${component}\` component of \`${owner.id}\`: the plugin's identity with this shard's apps only.`)}`;
}

/** 🏛️ Closes the lifted app implementations in one linked library. */
function appLibrarySource(library: AppPartitionV1, apps: CompositionAppV1[]): string {
  const variants = apps.map((app) => `        ${app.variant}(${appType(app)}),`).join("\n");
  return `//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.\n\n#![recursion_limit = "256"]\n\nuse semio_plugin::__semio_dispatch_PluginApp;\nuse semio_plugin::plugin_app_close_prelude::*;\n\nsemio_framework_dispatch_macros::dyn_enum_close! {\n    /// 🎛️ Mounted app dispatch for this artifact dialect.\n    pub enum ${library.enum}: PluginApp {\n${variants}\n    }\n}\n`;
}

function rustSource(owner: OwnerV1, rows: CompositionContributionV1[], shardCrates: Map<string, string>, shardPackages: Map<string, string>, registrationCrates: Map<string, string>): string {
  const apps = ownerApps(owner, rows), partitions = appPartitions(owner);
  const { variants, conversions: appConversions } = appDispatchSource(apps, partitions, shardCrates, owner.enum);
  const conversions = owner.appLibraries ? "" : appConversions;
  const registrations = owner.shards.length ? owner.shards.map((shard) => shardRegistrationSource(owner, shard, rows, shardPackages.get(shard.root)!)).join("\n") : owner.appLibraries ? registeredSource(apps, partitions, registrationCrates) : registrationSource(apps);
  return `//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.\n${owner.main ? "" : "\n#![recursion_limit = \"512\"]\n"}\nuse semio_plugin::__semio_dispatch_PluginApp;\nuse semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};\nuse semio_plugin::plugin_app_close_prelude::*;\nuse semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};\n\nsemio_framework_dispatch_macros::dyn_enum_close! {\n    /// 🗃️ The present owner-authored runtime app contributions.\n    pub enum ${owner.enum}: PluginApp {\n${variants}\n    }\n}\n\n${conversions}${pluginSource(owner, rows, owner.enum, registrations, "🔌️ Builds the exact present artifact and app contributions.")}`;
}

/** 🌱️ The one-line root of an owner's `🧩️component` cdylib crate: the entry point over its library's `plugin` and app enum. */
function componentSource(owner: OwnerV1, library: string, crate: string, emoji: string): string {
  const apps = owner.main ? `${crate}::plugin::${owner.enum}` : `${crate}::${owner.enum}`;
  return `//! ${emoji} The \`${owner.id}\` plugin component: the one cdylib of \`${library}\`, holding only its entry point.\n\nsemio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, ${crate}::plugin, ${apps});\n`;
}

/** 🌱️ The one-line root of a shard's `🧩️component` cdylib crate: the entry point over the shard's own `plugin` and app enum. */
function shardComponentSource(owner: OwnerV1, shard: AppPartitionV1, library: string, emoji: string): string {
  const crate = library.replaceAll("-", "_");
  return `//! ${emoji} The \`${library}\` component of the \`${owner.id}\` plugin: the cdylib of one runtime shard, holding only its entry point.\n\nsemio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, ${crate}::plugin, ${crate}::${shard.enum});\n`;
}

/** 📂️ An owner's directory inside the hub root: the hub root itself for the catalog owner, else its root file's directory. */
function ownerDirectory(owner: OwnerV1): string {
  return owner.main ? "." : dirname(owner.root);
}

function region(source: string, name: string, content: string): string {
  const begin = `# 🧩️ ${name}\n`, end = `# /🧩️ ${name}`;
  const start = source.indexOf(begin), finish = source.indexOf(end);
  if (start < 0 || finish < start || source.indexOf(begin, start + begin.length) >= 0 || source.indexOf(end, finish + end.length) >= 0) throw new Error(`Missing or repeated composition output region: ${name}`);
  return source.slice(0, start + begin.length) + content + (content ? "\n" : "") + source.slice(finish);
}

/** 🔤️ The Rust path prefixes a contribution's symbols may start with: its package and its declared symbol packages. */
function symbolPrefixes(contribution: CompositionContributionV1): string[] {
  return [contribution.package, ...contribution.symbolPackages].map((name) => name.replaceAll("-", "_") + "::");
}

/** 🧮️ Keeps the first occurrence of every name, preserving contribution order. */
function unique(names: readonly string[]): string[] {
  return [...new Set(names)];
}

/** 📦️ The Cargo dependencies one hosted contribution brings: its package, the catalog package whose declaration hosts
 * its complete runtime, and every symbol package its apps name. */
function hostedPackages(row: CompositionContributionV1): string[] {
  return [row.package, ...(row.catalogPackage === null ? [] : [row.catalogPackage]), ...row.symbolPackages];
}

/** 🪪️ The Cargo dependencies the registration of one hosted contribution names: its package and the symbol packages of its apps. */
function registrationPackages(row: CompositionContributionV1): string[] {
  return [row.package, ...row.symbolPackages];
}

/** 👑️ Reads all physically present declared contribution owners and validates their source bindings. */
export function readStdioCompositionInputs(repoRoot: string, hubRoot: string): InputV1[] {
  const manifest = Bun.TOML.parse(read(hubRoot, COMPONENT_MANIFEST)) as any;
  const roots = manifest.package?.metadata?.semio?.sources?.artifacts;
  if (!Array.isArray(roots) || roots.some((root) => typeof root !== "string")) throw new Error("Stdio composition has no authored artifact source authority");
  const inputs: InputV1[] = [];
  for (const root of roots) {
    const directory = physical(repoRoot, relative(repoRoot, resolve(hubRoot, dirname(COMPONENT_MANIFEST), root)), false);
    observeCargoPreparationInputV1(directory,"directory");
    for (const entry of readdirSync(directory, { withFileTypes: true }).sort((a, b) => Buffer.compare(Buffer.from(a.name), Buffer.from(b.name)))) {
      if (entry.isSymbolicLink()) throw new Error(`Stdio contribution owner is a symlink: ${entry.name}`);
      if (!entry.isDirectory()) continue;
      const artifactRoot = resolve(directory, entry.name), packagePath = resolve(artifactRoot, "📦️packages/🦀️rust/Cargo.toml");
      const declarations = [resolve(artifactRoot, "🧩️composition/🔣️.json"), resolve(artifactRoot, "📜️artifact-definition.json")];
      for (const candidate of [packagePath, ...declarations]) observeCargoPreparationInputV1(candidate, "presence");
      const hasPackage = existsSync(packagePath);
      const hasDeclaration = declarations.some(path => lstatSync(path, { throwIfNoEntry: false }) !== undefined);
      if (!hasPackage && !hasDeclaration) continue;
      if (!hasPackage) throw new Error(`Present Stdio artifact has no Cargo owner: ${entry.name}`);
      const observed = new Map<string, string>();
      const capture = (path: string): string => {
        const bytes = readFileSync(physical(artifactRoot, relative(artifactRoot, path)));
        observeCargoPreparationInputV1(path,"file",bytes);
        observed.set(path, createHash("sha256").update(bytes).digest("hex"));
        return bytes.toString("utf8");
      };
      const packageSource = capture(packagePath), packageManifest = Bun.TOML.parse(packageSource) as any;
      const metadata = packageManifest.package?.metadata?.semio;
      const authority = metadata?.composition;
      if (authority === undefined && metadata?.role === "library" && !hasDeclaration) continue;
      if (!authority || Object.keys(authority).join(",") !== "manifest" || typeof authority.manifest !== "string") throw new Error(`Present Stdio artifact has no declared composition contribution: ${entry.name}`);
      const contribution = admitCompositionContributionV1(JSON.parse(capture(resolve(dirname(packagePath), authority.manifest))));
      if (Object.keys(packageManifest.features ?? {}).some((feature) => feature !== "default" && feature !== "testkit")) throw new Error(`Contribution Cargo owner carries a consumer-selected feature: ${entry.name}`);
      if (contribution.package !== packageManifest.package.name) throw new Error(`Contribution package does not match its physical Cargo owner: ${entry.name}`);
      const prefixes = symbolPrefixes(contribution);
      if (contribution.apps.some((app) => !prefixes.some((prefix) => app.type.startsWith(prefix)) || !prefixes.some((prefix) => app.factory.startsWith(prefix)))) throw new Error(`Contribution app symbols escape their Cargo owners: ${entry.name}`);
      const ownInput = (path: string): string => {
        const absolute = resolve(repoRoot, path), local = relative(artifactRoot, absolute);
        if (local === ".." || local.startsWith(".." + sep)) throw new Error("Native factory export escapes its actual artifact owner");
        return absolute;
      };
      const nativeReceipts = resolveCompositionNativeFactoriesV1(contribution, (path, factoryId) => {
        const definition = JSON.parse(capture(ownInput(path)));
        const matches = definition.codecs?.filter((codec: any) => codec.native_factory?.factory_id === factoryId);
        if (!matches || matches.length !== 1 || matches[0].status !== "implemented" || matches[0].executable_registration !== true) throw new Error(`Native factory export is missing, ambiguous or unavailable: ${factoryId}`);
        return { descriptorCodecId: matches[0].id, factory: matches[0].native_factory };
      }, path => {
        const absolute = ownInput(path);
        capture(absolute);
        return observed.get(absolute)!;
      });
      inputs.push({ directory: artifactRoot, manifest: packagePath, contribution, observed, nativeReceipts });
    }
  }
  selectCompositionContributionsV1(inputs.map((input) => input.contribution), "full");
  return inputs;
}

function selectedRows(inputs: InputV1[]) {
  return selectCompositionContributionsV1(inputs.map(input => input.contribution), "full").map(row => ({ ...row, nativeReceipts: inputs.find(input => input.contribution.package === row.package)!.nativeReceipts }));
}

function selectedReceipts(rows: ReturnType<typeof selectedRows>): CompositionOwnedNativeReceiptV1[] {
  return rows.flatMap(row => row.nativeReceipts).sort((a, b) => Buffer.compare(Buffer.from(a.receipt.factory_id), Buffer.from(b.receipt.factory_id)));
}

function validateSelectedNativeOwnership(rows: ReturnType<typeof selectedRows>): void {
  const selected = selectedReceipts(rows);
  const receipt = (row: CompositionOwnedNativeReceiptV1) => ({ factory: row.receipt.factory_id, artifact: row.receipt.artifact, schema: row.receipt.artifact_schema, hash: row.receipt.pack_schema_hash, descriptor: row.receipt.descriptor_codec_id, capability: row.receipt.runtime_capability_id, extension: row.receipt.extension, protocol: row.receipt.protocol_source_sha256 });
  const codecs = rows.flatMap(row => row.nativeFactories.map(factory => {
    const matches = selected.filter(entry => entry.receipt.factory_id === factory.factoryId && entry.owner === factory.owner);
    if (matches.length !== 1) throw Error(`Native factory ${factory.factoryId} has no exact authored owner receipt`);
    return { owner: factory.owner, ...receipt(matches[0]!) };
  }));
  const providers = [...new Set(selected.map(entry => entry.owner))].map(owner => ({ owner, receipts: selected.filter(entry => entry.owner === owner).map(receipt) }));
  validateNativeOwnership({ localOwner: "stdio", codecs, providers });
}

/** 📇️ Renders the exact selected catalog source. */
function catalogRustV1(rows: readonly CompositionContributionV1[]): string {
  const catalogCrate = (row: CompositionContributionV1) => row.runtimeHost === undefined ? row.catalogPackage ?? row.package : row.package;
  const runtimeHosts = rows.filter(row => row.runtimeHost !== undefined);
  const nativeOwners = [...new Set(rows.flatMap(row => row.nativeFactories.map(factory => factory.owner)))].sort();
  const nativeProjections = nativeOwners.map(owner => `${JSON.stringify(owner)} => Some(include_str!(${JSON.stringify(`../../🔌️plugin/📇️catalog/📜️native-codec-factories${owner === "stdio" ? "" : `-${owner.replace(/^stdio-/u, "")}`}.json`)})),`).join(" ");
  const hostedContribution = (row: CompositionContributionV1) => { const crate = row.package.replaceAll("-", "_"); return `ArtifactContribution { definition_constraint: None, identity: ${JSON.stringify(row.artifact)}, schema: ${crate}::ARTIFACT_DEFINITION_SCHEMA, definition: ${crate}::definition, assembly: || semio_s_artifact_stdio_contract::definition_only_assembly(${JSON.stringify(row.artifact)}, ${crate}::definition()?), formats: ${crate}::formats, native_codecs: || Vec::new() }`; };
  return `fn selected_contributions() -> Vec<ArtifactContribution> { vec![${rows.map((row) => row.runtimeHost === undefined ? `${catalogCrate(row).replaceAll("-", "_")}::contribution()` : hostedContribution(row)).join(", ")}] }\n\nfn selected_runtime_hosts() -> &'static [(&'static str, &'static str)] { &[${runtimeHosts.map((row) => `(${JSON.stringify(row.artifact)}, ${JSON.stringify(row.runtimeHost)})`).join(", ")}] }\n\nfn selected_native_factory_owners() -> &'static [(&'static str, &'static str)] { &[${rows.flatMap(row => row.nativeFactories).map(factory => `(${JSON.stringify(factory.factoryId)}, ${JSON.stringify(factory.owner)})`).join(", ")}] }\n\nfn selected_native_contributions() -> Vec<ArtifactContribution> { vec![${rows.filter(row => row.nativeFactories.length > 0).map(row => `${(row.catalogPackage ?? row.package).replaceAll("-", "_")}::contribution()`).join(", ")}] }\n\nfn selected_native_projection(owner: &str) -> Option<&'static str> { match owner { ${nativeProjections} _ => None } }\n\n#[cfg(not(target_arch = "wasm32"))]\nfn selected_runtime_contributions() -> Vec<ArtifactContribution> { vec![${rows.map((row) => `${(row.catalogPackage ?? row.package).replaceAll("-", "_")}::contribution()`).join(", ")}] }\n`;
}
/** 📋️ Verifies the selected catalog's generated Rust against the authored composition. */
function verifyStdioCatalogRustV1(hubRoot: string, rows: readonly CompositionContributionV1[]): void {
  if (read(hubRoot, "🤖️generated/🧩️composition/🦀️.rs") !== catalogRustV1(rows)) {
    throw new Error("Stdio catalog Rust is stale; run composition prepare");
  }
}

/** 🪪️ Returns exact native factory owners from the verified selected catalog. */
export function readStdioCompositionNativeOwnersV1(repoRoot: string, hubRoot: string): readonly Readonly<{ owner: string; factoryId: string }>[] {
  const rows = selectedRows(readStdioCompositionInputs(repoRoot, hubRoot));
  validateSelectedNativeOwnership(rows);
  verifyStdioCatalogRustV1(hubRoot, rows);
  return selectedReceipts(rows).map(({ owner, receipt }) => ({ owner, factoryId: receipt.factory_id }));
}

/** 📜️ Publishes the selected schema and receipt inputs used by catalog consumers. */
export function prepareStdioCatalogDefinition(repoRoot: string, hubRoot: string, options: { validateComposition?: boolean } = {}): { definitions: number; receipts: number; bytes: number } {
  observeCargoPreparationSourceV1(fileURLToPath(import.meta.url),fileURLToPath(new URL("./📋️contract/🟦️.ts",import.meta.url)),fileURLToPath(new URL("./📋️contract/🏠️native-ownership/🟦️.ts",import.meta.url)));
  const inputs = readStdioCompositionInputs(repoRoot, hubRoot), rows = selectedRows(inputs);
  validateSelectedNativeOwnership(rows);
  if (options.validateComposition) verifyStdioCatalogRustV1(hubRoot, rows);
  const path = resolve(hubRoot, "🤖️generated/📜️catalog/🗜️.bin"), directory = dirname(path);
  const definitions = rows.map(row => {
    const owner = inputs.find(input => input.contribution.package === row.package)!;
    const leaf = "📜️artifact-definition.json", path = resolve(owner.directory, leaf), source = read(owner.directory, leaf);
    if (JSON.parse(source).id !== `s.stdio.${row.artifact}`) throw new Error("Catalog definition differs from its selected artifact");
    const digest = createHash("sha256").update(source).digest("hex");
    if (owner.observed.has(path) && owner.observed.get(path) !== digest) throw new Error("Catalog definition changed during preparation");
    owner.observed.set(path, digest);
    return { artifact: row.artifact, definition: source, owners: row.nativeFactories.map(factory => ({ factory_id: factory.factoryId, owner: factory.owner })) };
  });
  const selected = selectedReceipts(rows);
  const ownerIds = [...new Set(["stdio", ...selected.map(row => row.owner)])].sort();
  const providers = ownerIds.map(owner => projectCompositionNativeProviderV1(owner, selected));
  const receipts = selected.map(row => row.receipt);
  const source = Buffer.from(JSON.stringify({ schema: "semio.stdio.catalog-input/v2", definitions, providers }));
  if (source.length > 1024 * 1024) throw new Error("Catalog definition projection exceeds 1 MiB");
  const bytes = deflateRawSync(source);
  if (bytes.length > 128 * 1024) throw new Error("Compressed catalog definition projection exceeds 128 KiB");
  for (const input of inputs) for (const [path, digest] of input.observed) if (createHash("sha256").update(readFileSync(physical(repoRoot, relative(repoRoot, path)))).digest("hex") !== digest) throw new Error(`Catalog input changed during preparation: ${path}`);
  for (const candidate of [dirname(directory), directory, path]) if (existsSync(candidate) && lstatSync(candidate).isSymbolicLink()) throw new Error("Catalog projection follows a symlink");
  if (!existsSync(path) || !readFileSync(physical(hubRoot, relative(hubRoot, path))).equals(bytes)) {
    mkdirSync(directory, { recursive: true });
    writeFileSync(path, bytes);
  }
  observeCargoPreparationOutputV1(path, bytes);
  return { definitions: definitions.length, receipts: receipts.length, bytes: bytes.length };
}

/** ⚖️ Most editors one generated editor catalog law crate instantiates: a larger composition owner is carved into balanced parts so each test unit, rustc and its linker together, stays under the warden's local unit cap (19 semio editors held 9954 MB of a 9830 MB cap, 10 office editors fit). */
const LAW_CRATE_EDITORS = 10;

/** 🛂️ Refreshes only this composition's authored output regions and source projections. */
export function prepareStdioComposition(repoRoot: string, hubRoot: string, selectedOwner?: string, excludedOwner?: string): { contributions: number; apps: number; receipts: number } {
  observeCargoPreparationSourceV1(fileURLToPath(import.meta.url),fileURLToPath(new URL("./📋️contract/🟦️.ts",import.meta.url)),fileURLToPath(new URL("./📋️contract/🏠️native-ownership/🟦️.ts",import.meta.url)));
  const inputs = readStdioCompositionInputs(repoRoot, hubRoot), rows = selectedRows(inputs);
  const ownerSource = read(hubRoot, "🧩️composition/🔣️.json"), config = owners(JSON.parse(ownerSource)), ids = new Set(config.map((owner) => owner.id));
  if (rows.some((row) => row.apps.some((app) => !ids.has(app.owner)) || row.playgrounds.some((entry) => !ids.has(entry.owner)))) throw new Error("Artifact app contribution targets an undeclared composition owner");
  if (rows.some(row => row.nativeFactories.some(factory => !ids.has(factory.owner)))) throw new Error("Artifact native factory targets an undeclared composition owner");
  if (rows.some(row => row.nativeFactories.some(factory => factory.owner !== "stdio" && !factory.owner.startsWith("stdio-")))) throw new Error("Native codec owner must use the stdio namespace");
  if (rows.some((row) => row.runtimeHost !== undefined && !config.some((owner) => owner.id === row.runtimeHost && !owner.main))) throw new Error("Artifact runtime host is not a declared deployable composition owner");
  const selected = selectedOwner === undefined ? undefined : config.find(owner => owner.id === selectedOwner);
  if (selectedOwner !== undefined && !selected) throw Error("Unknown Stdio composition owner");
  const allowed = selected === undefined ? undefined : new Set([selected.root, ...["📦️packages/🦀️rust/Cargo.toml",COMPONENT_MANIFEST,"🧩️component/🦀️.rs"].map(path => join(ownerDirectory(selected),path)), ...appPartitions(selected).flatMap(partition => [partition,...(partition.appLibraries ?? [])]).flatMap(partition => [partition.root,join(dirname(partition.root),"📦️packages/🦀️rust/Cargo.toml"),...(selected.appLibraries ? [join(dirname(partition.root),"🪪️registration/🦀️.rs"),join(dirname(partition.root),"🪪️registration/📦️packages/🦀️rust/Cargo.toml")] : [join(dirname(partition.root),"🧩️component/🦀️.rs")])])].map(path => resolve(hubRoot,path)));
  const outputs = new Map<string, { previous: string | undefined; next: string }>();
  let publishingOwner: string | undefined;
  const publish = (path: string, next: string) => {
    if (excludedOwner !== undefined && publishingOwner === excludedOwner) return;
    if (allowed && (publishingOwner !== selectedOwner || !allowed.has(resolve(hubRoot,path)))) return;
    const absolute = resolve(hubRoot, path), local = relative(hubRoot, absolute);
    if (local.startsWith(".." + sep) || local === "..") throw new Error("Composition output escapes its owner");
    let current = hubRoot;
    for (const part of local.split(sep)) { current = resolve(current, part); if (existsSync(current) && lstatSync(current).isSymbolicLink()) throw new Error("Composition output follows a symlink"); }
    const previous = existsSync(absolute) ? readFileSync(physical(hubRoot, path), "utf8") : undefined;
    outputs.set(absolute, { previous, next });
  };
  const shardManifest = (shard: AppPartitionV1) => relative(hubRoot, resolve(hubRoot, dirname(shard.root), "📦️packages/🦀️rust/Cargo.toml"));
  const allPartitions = config.flatMap(appPartitions).flatMap((shard) => [shard, ...(shard.appLibraries ?? [])]);
  const shardPackages = new Map(allPartitions.map((shard) => [shard.root, (Bun.TOML.parse(read(hubRoot, shardManifest(shard))) as { package: { name: string } }).package.name]));
  const shardCrates = new Map([...shardPackages].map(([root, name]) => [root, name.replaceAll("-", "_")]));
  const registrationManifest = (library: AppPartitionV1) => relative(hubRoot, resolve(hubRoot, dirname(library.root), "🪪️registration/📦️packages/🦀️rust/Cargo.toml"));
  const registrationPackageNames = new Map(config.filter((owner) => owner.appLibraries).flatMap(appPartitions).map((library) => [library.root, (Bun.TOML.parse(read(hubRoot, registrationManifest(library))) as { package: { name: string } }).package.name]));
  const registrationCrates = new Map([...registrationPackageNames].map(([root, name]) => [root, name.replaceAll("-", "_")]));
  const editors = rows.flatMap(row => row.apps).filter(app => app.role === "editor");
  const ownerCrate = (owner: OwnerV1) => { const { package: { name }, lib } = Bun.TOML.parse(read(hubRoot, relative(hubRoot, resolve(hubRoot, ownerDirectory(owner), "📦️packages/🦀️rust/Cargo.toml")))) as { package: { name: string }; lib?: { name?: string } }; return lib?.name ?? name.replaceAll("-", "_"); };
  const lawOwners = config.flatMap(owner => {
    const owned = editors.filter(app => app.owner === owner.id), parts = Math.ceil(owned.length / LAW_CRATE_EDITORS), size = Math.ceil(owned.length / Math.max(parts, 1)), folder = basename(dirname(owner.root)), name = `editor_catalog_${owner.id.replaceAll("-", "_")}`;
    return Array.from({ length: parts }, (_, index) => ({ owner, name: parts > 1 ? `${name}_${index + 1}` : name, folder: parts > 1 ? `${folder}/🧩️${index + 1}` : folder, crates: [ownerCrate(owner)], editors: owned.slice(index * size, (index + 1) * size) }));
  });
  if (selected?.main && allowed) {
    allowed.add(resolve(hubRoot,"🤖️generated/🧪️editor-laws/🦀️.rs"));
    for (const entry of lawOwners) allowed.add(resolve(hubRoot,`🤖️generated/🧪️editor-laws/${entry.folder}/🦀️.rs`));
  }
  for (const owner of config) {
    publishingOwner = owner.id;
    const partitions = appPartitions(owner);
    if (partitions.length) verifyPartitionCoverage(ownerApps(owner, rows).map((app) => app.variant), partitions, owner.id);
    publish(owner.root, rustSource(owner, rows, shardCrates, shardPackages, registrationCrates));
    const directory = ownerDirectory(owner), path = relative(hubRoot, resolve(hubRoot, directory, "📦️packages/🦀️rust/Cargo.toml")) || "📦️packages/🦀️rust/Cargo.toml";
    const componentPath = relative(hubRoot, resolve(hubRoot, directory, COMPONENT_MANIFEST));
    const hosted = rows.filter((row) => row.apps.some((app) => app.owner === owner.id));
    for (const shard of partitions) {
      if (owner.appLibraries) {
        publish(shard.root, appLibrarySource(shard, ownerApps(owner, rows, shard)));
        publish(relative(hubRoot, resolve(hubRoot, dirname(shard.root), "🪪️registration/🦀️.rs")), registrationLibrarySource(shard, ownerApps(owner, rows, shard), shardCrates.get(shard.root)!));
        publish(registrationManifest(shard), region(read(hubRoot, registrationManifest(shard)), "Composition Dependencies", unique(hosted.filter((row) => row.apps.some((app) => app.owner === owner.id && shard.variants.includes(app.variant))).flatMap(registrationPackages)).map((name) => `${name} = { workspace = true }`).join("\n")));
      } else {
        publish(shard.root, shardSource(owner, shard, rows, shardPackages.get(shard.root)!, shardCrates));
        publish(relative(hubRoot, resolve(hubRoot, dirname(shard.root), "🧩️component/🦀️.rs")), shardComponentSource(owner, shard, shardPackages.get(shard.root)!, basename(resolve(hubRoot, dirname(shard.root))).match(/^[^a-z0-9]+/u)?.[0] ?? "📗️"));
      }
      const dependenciesFor = (partition: AppPartitionV1) => unique(hosted.filter((row) => row.apps.some((app) => app.owner === owner.id && partition.variants.includes(app.variant))).flatMap(hostedPackages)).map((name) => `${name} = { workspace = true }`);
      const additions = (shard.appLibraries ?? []).map((library) => {
        publish(library.root, appLibrarySource(library, ownerApps(owner, rows, library)));
        publish(shardManifest(library), region(read(hubRoot, shardManifest(library)), "Composition Dependencies", dependenciesFor(library).join("\n")));
        const directory = relative(dirname(shardManifest(shard)), dirname(shardManifest(library))).split(sep).join("/");
        return `${shardPackages.get(library.root)} = { path = ${JSON.stringify(directory)} }`;
      });
      publish(shardManifest(shard), region(read(hubRoot, shardManifest(shard)), "Composition Dependencies", [...dependenciesFor(shard), ...additions].join("\n")));
    }
    const direct = unique([...(owner.main ? ["semio-hub-stdio-catalog-definition", ...rows.filter(row => row.runtimeHost === undefined).map(row => row.catalogPackage ?? row.package)] : []), ...(hosted.some((row) => row.runtimeHost === owner.id) ? ["semio-hub-stdio-catalog-projection"] : []), ...hosted.flatMap(hostedPackages)]);
    const shardDependencies = partitions.map((shard) => `${shardPackages.get(shard.root)} = { path = ${JSON.stringify(relative(dirname(resolve(hubRoot, path)), dirname(resolve(hubRoot, shardManifest(shard)))).split(sep).join("/"))} }`);
    const registrationDependencies = owner.appLibraries ? partitions.map((library) => `${registrationPackageNames.get(library.root)} = { path = ${JSON.stringify(relative(dirname(resolve(hubRoot, path)), dirname(resolve(hubRoot, registrationManifest(library)))).split(sep).join("/"))} }`) : [];
    const dependencies = [...direct.map((name) => `${name} = { workspace = true }`), ...shardDependencies, ...registrationDependencies].join("\n");
    let manifest = region(read(hubRoot, path), "Composition Dependencies", dependencies);
    if (owner.main) manifest = region(region(manifest, "Composition Test Dependencies", unique(rows.flatMap(hostedPackages)).filter((name) => !direct.includes(name)).map((name) => `${name} = { workspace = true }`).join("\n")), "Editor Catalog Tests", lawOwners.map(entry => `[[test]]\nname = "${entry.name}"\npath = "../../🤖️generated/🧪️editor-laws/${entry.folder}/🦀️.rs"`).join("\n\n"));
    publish(path, manifest);
    const playgrounds = rows.flatMap((row) => row.playgrounds.filter((entry) => entry.owner === owner.id));
    const playgroundSource = playgrounds.map((entry) => `[[package.metadata.semio.playground]]\nvariant = ${JSON.stringify(entry.variant)}\napp = ${JSON.stringify(entry.app)}\naliases = ${JSON.stringify(entry.aliases)}\nports = { react = ${entry.ports.react}, wgpu = ${entry.ports.wgpu} }${entry.devContribution === undefined ? "" : `\ndevContribution = ${JSON.stringify(entry.devContribution)}`}`).join("\n\n");
    publish(componentPath, region(read(hubRoot, componentPath), "Composition Playgrounds", playgroundSource));
    const { package: { name: library }, lib } = Bun.TOML.parse(manifest) as { package: { name: string }; lib?: { name?: string } };
    const emoji = basename(resolve(hubRoot, directory)).match(/^[^a-z0-9]+/u)?.[0] ?? "🧩️";
    publish(relative(hubRoot, resolve(hubRoot, directory, "🧩️component/🦀️.rs")), componentSource(owner, library, lib?.name ?? library.replaceAll("-", "_"), emoji));
  }
  publishingOwner = undefined;
  const catalogCrate = (row: CompositionContributionV1) => row.runtimeHost === undefined ? row.catalogPackage ?? row.package : row.package;
  const runtimeHosts = rows.filter((row) => row.runtimeHost !== undefined);
  const catalogManifest = region(read(hubRoot, CATALOG_MANIFEST), "Composition Dependencies", unique(rows.map(catalogCrate)).map((name) => `${name} = { workspace = true }`).join("\n"));
  publish(CATALOG_MANIFEST, region(catalogManifest, "Native Runtime Dependencies", unique(runtimeHosts.map((row) => row.catalogPackage ?? row.package)).map((name) => `${name} = { workspace = true }`).join("\n")));
  publish("🤖️generated/🧩️composition/🦀️.rs", catalogRustV1(rows));
  const mutationDescriptors = rows.flatMap(row => row.mutationDescriptors);
  for (const row of rows) {
    const prefixes = symbolPrefixes(row);
    if (row.mutationDescriptors.some(entry => !prefixes.some((prefix) => entry.snapshot.startsWith(prefix)) || !prefixes.some((prefix) => entry.mutation.startsWith(prefix)))) throw new Error("Mutation descriptor escapes its artifact packages");
    for (const coordinate of row.mutationCoordinates) {
      const directory = physical(repoRoot, coordinate.owner, false);
      const source = inputs.find(input => input.contribution.package === row.package)!;
      const local = relative(source.directory, directory);
      if (local === ".." || local.startsWith(".." + sep)) throw new Error("Mutation coordinate escapes its actual artifact owner");
      if (!lstatSync(directory).isDirectory() || coordinate.artifact !== row.nativeReceipts[0]?.receipt.artifact_kind && coordinate.artifact !== `s.stdio.${row.artifact}`) throw new Error("Invalid artifact-owned mutation coordinate");
    }
  }
  const descriptorPackages = unique(rows.flatMap((row) => row.mutationDescriptors.flatMap((entry) => [entry.snapshot, entry.mutation].map((path) => hostedPackages(row).find((name) => path.startsWith(name.replaceAll("-", "_") + "::"))!))));
  publish(BRIDGE_MANIFEST, region(read(hubRoot, BRIDGE_MANIFEST), "Composition Dependencies", descriptorPackages.map((name) => `${name} = { workspace = true }`).join("\n")));
  const aggregates = mutationDescriptors.map(entry => `    (${JSON.stringify(entry.name)}, descriptors::<${entry.snapshot}, ${entry.mutation}>),`).join("\n");
  const coordinates = rows.flatMap(row => row.mutationCoordinates).map(entry => `    (${[entry.artifact, entry.standard, entry.subset, entry.surface, entry.owner, entry.prefix].map(value => JSON.stringify(value)).join(", ")}),`).join("\n");
  publish("🤖️generated/🧩️mutations/🦀️.rs", `const AGGREGATES: &[(&str, fn() -> &'static [MutationLeafDescriptor])] = &[\n${aggregates}\n];\nconst COORDINATES: &[(&str, &str, &str, &str, &str, &str)] = &[\n${coordinates}\n];\n`);
  publishingOwner = config.find(owner => owner.main)?.id;
  publish("🤖️generated/🧪️editor-laws/🦀️.rs", `const EDITOR_COUNT: usize = ${editors.length};\n`);
  for (const entry of lawOwners) publish(`🤖️generated/🧪️editor-laws/${entry.folder}/🦀️.rs`, `//! ${entry.folder.match(/^[^a-z0-9]+/u)?.[0] ?? "✏️"} Editor catalog laws of the ${entry.owner.id} composition owner: only its editors and packages, so its test unit fits the local unit ceiling.\n\n#![recursion_limit = \"256\"]\n\n#[macro_use]\n#[path = "${"../".repeat(entry.folder.split("/").length + 2)}🧪️tests/✏️editor-catalog/⚖️laws/🦀️.rs"]\nmod laws;\n\neditor_catalog_laws! {\n    [${entry.crates.join(", ")}]\n${entry.editors.map(app => `    (${app.laws!.editing}, ${app.laws!.sqliteSnapshot}, ${app.type}, ${app.factory}),`).join("\n")}\n}\n`);
  publishingOwner = undefined;
  validateSelectedNativeOwnership(rows);
  const allReceipts = selectedReceipts(rows);
  resolveCompositionOpenTargetsV1(rows, allReceipts.map(entry => entry.receipt));
  const template = JSON.parse(read(hubRoot, "📇️publication/📜️native-catalog.json"));
  const declaration = JSON.parse(read(hubRoot, "📇️publication/🔣️.json"));
  declaration.publications = declaration.publications.filter((row: { id: string }) => !/^stdio(?:-[a-z0-9]+)*-native-codecs$/u.test(row.id));
  for (const owner of [...new Set(rows.flatMap(row => row.nativeFactories.map(factory => factory.owner)))].sort()) {
    const suffix = owner === "stdio" ? "" : `-${owner.slice("stdio-".length)}`;
    const provider = projectCompositionNativeProviderV1(owner, allReceipts);
    const receipts = provider.receipts;
    const ids = new Set(receipts.map(row => row.factory_id));
    const ownerRows = rows.map(row => ({ ...row, openTargets: row.openTargets.filter(target => ids.has(target.factoryId!)) }));
    const payload = { ...template, componentAdmission: owner === "stdio" ? template.componentAdmission : { status: "absent", limitBytes: template.componentAdmission.limitBytes }, pluginId: owner, packageId: `semio:${owner}`, nativeCodecs: receipts.map(row => ({ artifactKind: row.artifact_kind, artifactSchema: row.artifact_schema, packSchemaHash: row.pack_schema_hash, factoryId: row.factory_id, extension: row.extension, protocolSourceSha256: row.protocol_source_sha256 })), openTargets: resolveCompositionOpenTargetsV1(ownerRows, receipts) };
    const integrity = receipts.map((row, index) => ({ pointer: `/nativeCodecs/${index}/protocolSourceSha256`, path: relative(resolve(hubRoot, "📇️publication"), resolve(repoRoot, row.protocol_path)).split(sep).join("/") }));
    payload.openTargets.forEach((target, index) => {
      const receipt = receipts.find(row => row.factory_id === target.factoryId)!;
      integrity.push({ pointer: `/openTargets/${index}/protocolSourceSha256`, path: relative(resolve(hubRoot, "📇️publication"), resolve(repoRoot, receipt.protocol_path)).split(sep).join("/") });
    });
    publish(`🔌️plugin/📇️catalog/📜️native-codec-factories${suffix}.json`, JSON.stringify(provider, null, 2) + "\n");
    publish(`📇️publication/📜️native-catalog${suffix}.json`, JSON.stringify(payload, null, 2) + "\n");
    declaration.publications.push({ id: `${owner}-native-codecs`, output: `trusted-stdio${suffix}-catalog.json`, source: `📜️native-catalog${suffix}.json`, payloadSchema: "🧬️schema/🧬️trusted-stdio-catalog/🔣️.json", payloadDefinition: owner === "stdio" ? "/$defs/TrustedStdioCatalogV1" : "/$defs/TrustedNativeCatalogV1", integrity, componentAdmissionPointer: "/componentAdmission" });
  }
  publish("📇️publication/🔣️.json", JSON.stringify(declaration, null, 2) + "\n");
  if (read(hubRoot, "🧩️composition/🔣️.json") !== ownerSource) throw new Error("Composition owner authority changed during publication");
  for (const input of inputs) for (const [path, digest] of input.observed) if (createHash("sha256").update(readFileSync(physical(repoRoot, relative(repoRoot, path)))).digest("hex") !== digest) throw new Error(`Composition input changed during publication: ${path}`);
  for (const [path, output] of outputs) if ((existsSync(path) ? readFileSync(path, "utf8") : undefined) !== output.previous) throw new Error(`Composition output changed during publication: ${path}`);
  for (const [path, output] of outputs) if (output.previous !== output.next) { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, output.next); }
  for(const [path,output] of outputs)observeCargoPreparationOutputV1(path,output.next);
  return { contributions: rows.length, apps: rows.reduce((sum, row) => sum + row.apps.length, 0), receipts: allReceipts.length };
}
