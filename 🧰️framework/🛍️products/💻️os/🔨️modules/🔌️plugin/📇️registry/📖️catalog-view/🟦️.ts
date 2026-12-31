import { existsSync, readFileSync } from "node:fs";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { join, resolve } from "node:path";
import { playgroundClosureRootsV1, runtimeComponentClosure } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs";
import type { ComponentSourceOwnerV1, DeployedRegistryEntryV1 } from "../🔎️discovery/🧬️schema/🟦️.ts";
import {parsePluginBuildTargetV1, parseDeployedRegistryEntryV1 } from "../🔎️discovery/🧬️schema/🟦️.ts";
import type { PlaygroundEntry } from "../🎮️playground/📋️contract/🟦️.ts";
import { parseModuleDirectories, type ModuleDirectory } from "../📦️deployment/🟦️.ts";

export type GeneratedCatalogProjection = { readonly entries: readonly DeployedRegistryEntryV1[]; readonly playgrounds: readonly PlaygroundEntry[] };
export type PublishedCatalogSnapshotV1 = GeneratedCatalogProjection & {
  readonly sources: readonly ComponentSourceOwnerV1[];
  readonly catalogPlaygrounds: readonly {readonly variant:string;readonly pluginId:string;readonly aliases?:readonly string[];readonly app?:string;readonly guests?:readonly string[]}[];
  readonly diagnostics: readonly {readonly code:string;readonly pluginId:string;readonly detail?:string}[];
};

/** 🧭️ Rows plus playground declarations under one filter, whether the rows are deployed or only discovered as build sources. */
export type CatalogSelection<T extends ComponentSourceOwnerV1 = DeployedRegistryEntryV1> = { readonly entries: readonly T[]; readonly playgrounds: readonly PlaygroundEntry[] };

export const GENERATED_CATALOG_PROJECTION = "📇️catalog.json";

export const GENERATED_PLUGINS_PROJECTION = "🔌️plugins.json";

export const GENERATED_PLAYGROUNDS_PROJECTION = "🎠️playgrounds.json";

/** 📦️Admits only deployment directories declared by the supplied registry owners. */
export function registryModuleDirectories(entries: readonly ModuleDirectory[]): readonly ModuleDirectory[] {
  return parseModuleDirectories({ version: 1, modules: entries.map(({ pluginId, directoryName }) => ({ pluginId, directoryName })) });
}

/** 📖️ Reads the rows `generate` just projected into `🤖️generated` so one dev boot walks the repository once instead of once per consumer; the projection is the language-agnostic twin of [[generatePluginRegistry]] and [[generatePlaygroundRegistry]]. */
export function readGeneratedCatalogProjection(generatedDir = runtimeCatalogProjectionRootV1()): GeneratedCatalogProjection {
  if(generatedDir===undefined)return {entries:[],playgrounds:[]};
  return parsePublishedCatalogProjectionV1(JSON.parse(readFileSync(join(generatedDir, GENERATED_CATALOG_PROJECTION), "utf8")));
}

/** 🎮️ Reads the two projections published by a held playground session. */
export function readStagedPlaygroundCatalogProjectionV1(root: string): GeneratedCatalogProjection {
  return parseGeneratedCatalogProjectionV1({
    entries: JSON.parse(readFileSync(join(root, GENERATED_PLUGINS_PROJECTION), "utf8")),
    playgrounds: JSON.parse(readFileSync(join(root, GENERATED_PLAYGROUNDS_PROJECTION), "utf8")),
  });
}

/** 📚️ Reads one complete source and deployment snapshot from its committed publication. */
export function readPublishedCatalogSnapshotV1(generatedDir: string): PublishedCatalogSnapshotV1 {
  const value: unknown = JSON.parse(readFileSync(join(generatedDir, GENERATED_CATALOG_PROJECTION), "utf8"));
  const projection = parsePublishedCatalogProjectionV1(value);
  const snapshot = value as PublishedCatalogSnapshotV1;
  return {...projection, sources:snapshot.sources, catalogPlaygrounds:snapshot.catalogPlaygrounds, diagnostics:snapshot.diagnostics};
}

/** 📬️ Admits the complete committed catalog envelope and validates each projected row. */
export function parsePublishedCatalogProjectionV1(value: unknown): GeneratedCatalogProjection {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Invalid committed catalog projection");
  return parseGeneratedCatalogProjectionV1(value);
}

/** 📖️ Admits one projected catalog document: both row arrays are parsed row by row and the module directories must stay unique. */
export function parseGeneratedCatalogProjectionV1(value: unknown): GeneratedCatalogProjection {
  if (typeof value !== "object" || value === null || !("entries" in value) || !("playgrounds" in value) || !Array.isArray(value.entries) || !Array.isArray(value.playgrounds)) throw new Error("📇️registry: catalog projection requires entries and playgrounds row arrays");
  const entries = value.entries.map(parseDeployedRegistryEntryV1);
  registryModuleDirectories(entries);
  return { entries, playgrounds: value.playgrounds.map(parseProjectedPlaygroundV1) };
}

/** 🏠️ Host detection of projected rows: a variant, alias or bare plugin id whose crate declares
 * `[package.metadata.semio].host` and whose playground row names no `app`. A row that names one boots
 * that single artifact app standalone, even on the host crate (`🪐️space`'s Home and Space). */
export function projectedHostPluginFilter(projection: CatalogSelection<ComponentSourceOwnerV1>, pluginFilter?: string): boolean {
  if (!pluginFilter) return true;
  const variantRow = projection.playgrounds.find((row) => row.variant === pluginFilter || row.aliases.includes(pluginFilter));
  if (variantRow?.app !== undefined) return false;
  const pluginId = variantRow?.pluginId ?? pluginFilter;
  return projection.entries.some((entry) => entry.pluginId === pluginId && entry.host !== undefined);
}

/** 🎯️ Applies registry filter semantics to already projected rows. */
export function filterProjectedPluginRegistry<T extends ComponentSourceOwnerV1>(projection: CatalogSelection<T>, filterPlaygroundPlugin?: string): T[] {
  const entries = [...projection.entries].sort((a, b) => a.pluginId.localeCompare(b.pluginId));
  if (!filterPlaygroundPlugin) return entries;
  const hosted = projection.playgrounds.some((row) => (row.variant === filterPlaygroundPlugin || row.aliases.includes(filterPlaygroundPlugin)) && row.guests !== undefined);
  if (!hosted && projectedHostPluginFilter(projection, filterPlaygroundPlugin)) return entries;
  const ids = new Set(resolveProjectedPluginIdsV1(filterPlaygroundPlugin, projection.entries, projection.playgrounds));
  return entries.filter((entry) => ids.has(entry.pluginId));
}

/** 🎯️ Resolves one filter within the supplied rows alone; the playground row decides the target and whether it is app scoped. */
export function resolveProjectedPluginIdsV1(filter: string, entries: readonly ComponentSourceOwnerV1[], playgrounds: readonly { readonly variant: string; readonly aliases: readonly string[]; readonly pluginId: string; readonly app?: string; readonly guests?: readonly string[] }[]): readonly string[] {
  return closeProjectedPluginV1(filter, entries, playgrounds.find((p) => p.variant === filter || p.aliases.includes(filter)));
}

/** 🧮️ The runtime closure of one target plugin: empty when the rows do not declare it. */
export function closeProjectedPluginV1(filter: string, entries: readonly ComponentSourceOwnerV1[], row: { readonly pluginId: string; readonly app?: string; readonly guests?: readonly string[] } | undefined): readonly string[] {
  const roots = playgroundClosureRootsV1(row ?? { pluginId: filter });
  return roots.every((root) => entries.some((entry) => entry.pluginId === root.id)) ? runtimeComponentClosure(entries, roots) : [];
}


/** 📍️ A process receives the publication it operates on from its caller. */
export function runtimeCatalogProjectionRootV1():string|undefined{
  const path=process.env.SEMIO_PLUGIN_CATALOG;
  if(path===undefined)return undefined;
  if(!path||path.includes("\0"))throw Error("Explicit catalog root required");
  return path;
}
/** 📚️ The generated catalog root of a run: the caller's `SEMIO_PLUGIN_CATALOG`, else the output root the catalog owner's publication manifest declares; absent while neither exists. */
export function publishedCatalogProjectionRootV1(repoRoot:string,env:Readonly<Record<string,string|undefined>>=process.env):string|undefined{
  if(env.SEMIO_PLUGIN_CATALOG!==undefined)return resolve(repoRoot,env.SEMIO_PLUGIN_CATALOG);
  const publication=resolve(repoRoot,"✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json");
  return existsSync(publication)?resolve(repoRoot,(JSON.parse(readFileSync(publication,"utf8")) as {outputRoot:string}).outputRoot):undefined;
}
/** 📥️ Records the catalog root of a run in its environment, so the activation and everything it starts read the catalog the run itself reads; an environment without any catalog stays untouched. */
export function adoptCatalogProjectionRootV1(repoRoot:string,env:Record<string,string|undefined>=process.env):string|undefined{
  const root=publishedCatalogProjectionRootV1(repoRoot,env);
  if(root!==undefined)env.SEMIO_PLUGIN_CATALOG=root;
  return root;
}
/** 🛑️ The catalog root an operation that cannot run without a catalog must name: refuses with an English and German error that names `SEMIO_PLUGIN_CATALOG` when the caller supplied none. */
export function requiredRuntimeCatalogProjectionRootV1():string{
  const path=runtimeCatalogProjectionRootV1();
  if(path===undefined)throw Error("📇️registry: SEMIO_PLUGIN_CATALOG is not set; this operation needs the generated plugin catalog, so point SEMIO_PLUGIN_CATALOG at the catalog directory. / SEMIO_PLUGIN_CATALOG ist nicht gesetzt; diese Operation braucht den generierten Plugin-Katalog, setze SEMIO_PLUGIN_CATALOG auf das Katalogverzeichnis.");
  return path;
}
/** 📚️ Reads the projected catalog for operations that require one (activation, deployment inventory); callers without a catalog use [[readGeneratedCatalogProjection]] and receive the empty neutral catalog. */
export function readRequiredCatalogProjectionV1(generatedDir=requiredRuntimeCatalogProjectionRootV1()):GeneratedCatalogProjection{return readGeneratedCatalogProjection(generatedDir);}
/** 🧩️ Derives deployment inventory from supplied rows without application constants. */
export function catalogBuildInventoryV1(projection:GeneratedCatalogProjection){
  const plugins=projection.entries.filter(row=>row.role==="plugin"),extensions=projection.entries.filter(row=>row.role==="extension");
  const hosts=plugins.flatMap(row=>row.host?[{pluginId:row.pluginId,...row.host}]:[]);
  const defaults=projection.playgrounds.filter(row=>row.catalogDefault===true);
  if(defaults.length>1)throw Error("Catalog declares multiple defaults");
  return {plugins,extensions,hosts,playgrounds:projection.playgrounds,moduleDirectories:registryModuleDirectories(projection.entries),defaultVariant:defaults[0]?.variant};
}
export function runtimeCatalogBuildInventoryV1(){return catalogBuildInventoryV1(readRequiredCatalogProjectionV1());}
export type PluginBuildTarget=import("../🔎️discovery/🧬️schema/🟦️.ts").PluginBuildTargetV1;
export type PlaygroundBuildTarget=PlaygroundEntry;

/** 🎮️ Rejects malformed configured playground rows before a host resolves them. */
export function parseProjectedPlaygroundV1(value:unknown):PlaygroundEntry{
  if(!value||typeof value!=="object"||Array.isArray(value))throw Error("Malformed projected playground");
  const row=value as Record<string,unknown>,keys=["variant","pluginId","guests","cratePath","catalogDefault","app","brand","devContribution","compositionConfigPath","nativeLaunchPolicy","nativeHost","mcpHost","distDir","aliases","ports","userPorts","hub","dataDir","userDataDir","localOnly","viewerPath","examples","engines","assets"];
  if(Object.keys(row).some(key=>!keys.includes(key)))throw Error("Unknown projected playground field");
  for(const key of ["variant","pluginId","cratePath"])if(typeof row[key]!=="string"||!row[key])throw Error("Invalid projected playground "+key);
  for(const key of ["aliases","examples","engines"])if(!Array.isArray(row[key])||(row[key] as unknown[]).some(item=>typeof item!=="string"))throw Error("Invalid projected playground "+key);
  const ports=row.ports as Record<string,unknown>|undefined;
  if(!ports||typeof ports!=="object"||Array.isArray(ports)||Object.keys(ports).some(key=>!["react","wgpu"].includes(key))||![ports.react,ports.wgpu].every(port=>Number.isInteger(port)&&Number(port)>0&&Number(port)<=65535))throw Error("Invalid projected playground ports");
  if(!Array.isArray(row.assets))throw Error("Invalid projected playground assets");
  if(row.guests!==undefined&&(!Array.isArray(row.guests)||!row.guests.length||row.guests.some(item=>typeof item!=="string"||!item)))throw Error("Invalid projected playground guests");
  for(const key of ["catalogDefault","localOnly"])if(row[key]!==undefined&&typeof row[key]!=="boolean")throw Error("Invalid projected playground "+key);
  for(const key of ["app","brand","devContribution","compositionConfigPath","nativeLaunchPolicy","distDir","hub","dataDir","userDataDir","viewerPath"])if(row[key]!==undefined&&typeof row[key]!=="string")throw Error("Invalid projected playground "+key);
  return row as unknown as PlaygroundEntry;
}

/** 🏗️ Source inventory remains selectable while compiled deployment rows are withheld. */
export function readCatalogBuildSelectionV1(generatedDir=runtimeCatalogProjectionRootV1()): CatalogSelection<PluginBuildTarget> {
  if(generatedDir===undefined)return {entries:[],playgrounds:[]};
  const snapshot=readPublishedCatalogSnapshotV1(generatedDir);
  const entries=snapshot.sources.flatMap(row=>row.directoryName===undefined?[]:[parsePluginBuildTargetV1(row)]);
  return {entries,playgrounds:snapshot.catalogPlaygrounds.map(parseProjectedPlaygroundV1)};
}
