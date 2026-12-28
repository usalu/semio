import {runtimeCatalogBuildInventoryV1} from "../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";

/** 🧩️ Semantic activation freshness owner. */

import { resolveBootSourceContentHashes, SOURCE_FRESHNESS_COMPONENT_CONCURRENCY, mapBoundedV1, stagedModuleMtime, writeStagedSourceContentHash } from "../../../🔌️plugin/📦️packages/🦀️rust/🏗️build/🔍️freshness/🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, PLAYGROUND_SESSION_OUTPUT_ROOT_ENV, activationSourceFreshnessKey, developmentRuntimeRoot, nextActivationReceipt, playgroundSessionOutputPath, builtPluginModulesRootIn, publishActivationReceipt, readActivationReceipt, stagedModuleReportLines, stagedModuleVerdict, type PreparedComponentFacts, type StagedModuleFacts, type StagedModuleVerdict } from "../🟦️.ts";

import { constants as fsConstants, createReadStream, createWriteStream, copyFileSync, cpSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, renameSync, rmSync, rmdirSync, statSync, unlinkSync, watch, writeFileSync } from "node:fs";

import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";

import { filterProjectedPluginRegistry, readRequiredCatalogProjectionV1 } from "../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";

import { generatePluginRegistry, type DeployedRegistryEntryV1 } from "../../../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";

import { defaultExtensionInstallRoot, EXTENSION_INSTALL_META, EXTENSION_WATCH_MARKER } from "../../../🔌️plugin/🏪️store/📥️installation/🟦️.ts";

import { MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY, MODULE_HOT_SWAP_FILE, MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE, moduleDirectoryName, parseModuleDirectories, moduleIdForDirectoryName, moduleRoutePath, componentOwnerRootV1 } from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";

import { findWorkspaceRoot } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const repoRoot = findWorkspaceRoot();

import { resolveCatalogFilterPluginId } from "../../../🔌️plugin/📦️packages/🦀️rust/🏗️build/📋️plan/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../🔌️plugin/📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";




/** 🩺️ Reads one component's staged module directory into the pure facts
 * {@link preparedComponentVerdict} decides on — the ONE disk reader the preparation pass and the
 * activation receipt share, so "prepared" means the same thing in both. A crate that never compiled
 * leaves no directory, and an unreadable descriptor is a fact here, never a thrown error. The staged
 * receipt's source list is re-hashed against the selected tree, so a module with different sources is
 * refused instead of served. */
export function stagedComponentFacts(moduleRoot: string, pluginId: string, sourceRoot = repoRoot): PreparedComponentFacts {
  const directory = join(moduleRoot, moduleDirectoryName(pluginId, runtimeCatalogBuildInventoryV1().moduleDirectories));
  if (!existsSync(directory)) return { pluginId, directoryPresent: false, bridgePresent: false, artifactMarkerPresent: false };
  let descriptorPluginId: string | undefined;
  try { descriptorPluginId = JSON.parse(readFileSync(join(directory, "🔣️.json"), "utf8")).manifest?.pluginId as string | undefined; } catch { descriptorPluginId = undefined; }
  return {
    pluginId,
    directoryPresent: true,
    descriptorPluginId,
    bridgePresent: existsSync(join(directory, MODULE_BRIDGE_FILE)),
    artifactMarkerPresent: existsSync(join(directory, ".semio-artifact.json")),
    sourceVerdict: readComponentSourceVerdictV1(directory, sourceRoot),
  };
}

/** 🔎️ Collects one variant's staged-module freshness facts out of the ONE staging root: the
 * activation receipt names what was activated, each component's owner tree supplies the newest source
 * mtime, and the extension install root supplies the published package hash. Read-only and asynchronous — it never builds,
 * never writes, and never blocks a serve (bounded: {@link SOURCE_FRESHNESS_COMPONENT_CONCURRENCY} components at once, `signal` cancels); its whole job is that a served module which is behind its own
 * crate says so out loud instead of looking like "the rebuild did not take". */
export async function collectStagedModuleFacts(options: {
  readonly moduleRoot: string;
  readonly installRoot: string;
  readonly freshnessRoot?: string;
  readonly receipt?: { readonly plugins: readonly { readonly pluginId: string; readonly artifactSha256: string; readonly sourceContentSha256?: string }[] };
  readonly components: readonly DeployedRegistryEntryV1[];
  readonly signal?: AbortSignal;
}): Promise<readonly StagedModuleFacts[]> {
  const activated = new Map((options.receipt?.plugins ?? []).map((row) => [row.pluginId, row.artifactSha256]));
  const activatedSource = new Map((options.receipt?.plugins ?? []).map((row) => [row.pluginId, (row as { sourceContentSha256?: string }).sourceContentSha256]));
  return mapBoundedV1(options.components, SOURCE_FRESHNESS_COMPONENT_CONCURRENCY, async (target): Promise<StagedModuleFacts> => {
    const directoryName = moduleDirectoryName(target.pluginId, parseModuleDirectories({version: 1, modules: [{pluginId: target.pluginId, directoryName: target.directoryName}]}));
    const installedMeta = join(options.installRoot, directoryName, EXTENSION_INSTALL_META);
    let installedPackageHash: string | undefined;
    if (existsSync(installedMeta)) {
      try { installedPackageHash = JSON.parse(readFileSync(installedMeta, "utf8")).packageHash as string; } catch { installedPackageHash = undefined; }
    }
    const moduleDirectory = join(options.moduleRoot, directoryName);
    const sourceRoot = join(repoRoot, componentOwnerRootV1(target.cratePath));
    const receiptSource = activatedSource.get(target.pluginId);
    const stagedAtMs = stagedModuleMtime(moduleDirectory);
    const hashes = await resolveBootSourceContentHashes({
      sourceRoot,
      moduleDirectory: options.freshnessRoot ? join(options.freshnessRoot, activationSourceFreshnessKey(target.pluginId)) : moduleDirectory,
      receiptSourceContentSha256: receiptSource,
      signal: options.signal,
    });
    return {
      pluginId: target.pluginId,
      role: target.role === "extension" ? "extension" : "plugin",
      activationTracked: options.receipt !== undefined,
      stagedAtMs,
      newestSourceMs: hashes.newestSourceMs,
      newestSourcePath: hashes.newestSourcePath ? relative(repoRoot, hashes.newestSourcePath).split(/[\\/]/).join("/") : undefined,
      sourceContentSha256: hashes.sourceContentSha256,
      stagedSourceContentSha256: hashes.stagedSourceContentSha256,
      receiptArtifactSha256: activated.get(target.pluginId),
      installedPackageHash,
    };
  }, options.signal);
}

/** 📣️ Prints one `[stale]` line per component whose served bytes are behind, each naming the exact
 * build target that fixes it. Called at serve start and again on every activation-receipt change, so a
 * restage that lands while the server runs retires its own warning. */
export function reportStagedModuleFreshness(variant: string, renderer: "react" | "wgpu", profile: "prototype" | "release", facts: readonly StagedModuleFacts[]): readonly StagedModuleVerdict[] {
  const verdicts = facts.map(stagedModuleVerdict);
  const lines = stagedModuleReportLines(verdicts, `repo run @semio-tech/framework-os-dev:activate-${variant}-${renderer}-${profile}`);
  for (const line of lines) console.warn(line);
  if (lines.length === 0) console.log(`[fresh] ${facts.length} staged components match their sources and the activation receipt`);
  return verdicts;
}

/** 🔎️ Serve-start freshness pass over the one staging root — never throws: a dev server that
 * refuses to start over a stale module is worse than one that says which module is stale. */
async function reportServeStagedModuleFreshness(variant: string, renderer: "react" | "wgpu", profile: "prototype" | "release", runtime: string, receipt?: { readonly plugins: readonly { readonly pluginId: string; readonly artifactSha256: string }[] }): Promise<void> {
  try {
    const projection = readRequiredCatalogProjectionV1();
    const selected = new Set(filterProjectedPluginRegistry(projection, resolveCatalogFilterPluginId(variant,projection)).map((entry) => entry.pluginId));
    const components = projection.entries.filter((entry) => selected.has(entry.pluginId));
    reportStagedModuleFreshness(variant, renderer, profile, await collectStagedModuleFacts({
      moduleRoot: builtPluginModulesRootIn(repoRoot, profile),
      installRoot: join(runtime, "extensions"),
      freshnessRoot: join(runtime, "🔖️"),
      receipt,
      components,
    }));
  } catch (error) {
    console.warn(`[stale] freshness check unavailable: ${String(error)}`);
  }
}

export { reportServeStagedModuleFreshness };
