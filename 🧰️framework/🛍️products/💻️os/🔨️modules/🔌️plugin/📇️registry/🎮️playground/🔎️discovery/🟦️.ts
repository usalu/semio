import { examplesForApp, type ManifestExample } from "../../../../../../../🔨️modules/🛂️manifest/🗣️contributions-and-examples/🟦️.ts";
import type { ArtifactDialect } from "@semio-tech/schema-ts/artifact-reference";
import { declaredPlaygroundCatalogDefaultV1 } from "../⭐️default/🟦️.ts";
import { declaredPlaygroundCompositionPathV1 } from "../🧩️composition/🟦️.ts";
import type { AssetSpecRow, PlaygroundEntry } from "../📋️contract/🟦️.ts";
import { parseTileProxyAssetSpecV1 } from "../../../../../../../🔨️modules/🖼️assets/📦️packages/🟦️typescript/🗺️tile-proxy/🟦️.ts";
import { admitPlaygroundNativeHostV1, parsePlaygroundNativeHostV1, nativeHostFilesystemViewV1, nativeHostTextSourceViewV1, type PlaygroundNativeHostV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";
import { existsSync, readFileSync } from "node:fs";
import { join, posix, relative } from "node:path";
import type { RegistryCatalogInputView } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { registryCatalogInputView, registryExampleCatalog } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { generatePluginRegistry, parseTomlStringArray, readDescriptorJson, tomlBlocksAfterHeader, TAXONOMY, type DeployedRegistryEntryV1, type GeneratePluginRegistryOptions, type RegistryChannelDiagnosticV1 } from "../../🔎️discovery/🟦️.ts";
import { hostedPlaygroundOwnerV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";
import { runtimeParseTomlV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

/** 🔢️ Every integer in a `key = [1, 2]` inline TOML array found inside `text` (used for
 * sub-blocks like `user_ports = { react = [...], wgpu = [...] }` where `react`/`wgpu` aren't at the
 * start of a line). */
export function parseTomlInlineNumberArray(text: string, key: string): number[] {
  const match = text.match(new RegExp(`${key}\\s*=\\s*\\[([^\\]]*)\\]`));
  const body = match?.[1];
  if (body === undefined) return [];
  return [...body.matchAll(/\d+/g)].map((m) => Number(m[0]));
}

export function parsePlaygroundBlock(block: string, declaringPluginId: string, cratePath: string): PlaygroundEntry | undefined {
  const variant = block.match(/^variant\s*=\s*"([^"]+)"/m)?.[1];
  if (!variant) return undefined;
  const catalogDefault = declaredPlaygroundCatalogDefaultV1(block);
  const app = block.match(/^app\s*=\s*"([^"]+)"/m)?.[1];
  const brand = block.match(/^brand\s*=\s*"([^"]+)"/m)?.[1];
  const devContribution = block.match(/^devContribution\s*=\s*"([^"]+)"/m)?.[1];
  const compositionConfigPath = declaredPlaygroundCompositionPathV1(block);
  const distDir = block.match(/^distDir\s*=\s*"([^"]+)"/m)?.[1];
  const aliases = parseTomlStringArray(block, "aliases");
  const { pluginId, guests } = hostedPlaygroundOwnerV1(runtimeParseTomlV1(block) as Record<string, unknown>, declaringPluginId);
  const portsBlock = block.match(/^ports\s*=\s*\{([^}]*)\}/m)?.[1];
  const react = portsBlock?.match(/react\s*=\s*(\d+)/)?.[1];
  const wgpu = portsBlock?.match(/wgpu\s*=\s*(\d+)/)?.[1];
  if (!react || !wgpu) return undefined;
  const userPortsBlock = block.match(/^user_ports\s*=\s*\{([^}]*)\}/m)?.[1];
  const userPortsReact = userPortsBlock ? parseTomlInlineNumberArray(userPortsBlock, "react") : [];
  const userPortsWgpu = userPortsBlock ? parseTomlInlineNumberArray(userPortsBlock, "wgpu") : [];
  const userPorts = userPortsReact.length > 0 && userPortsWgpu.length > 0 ? { react: userPortsReact, wgpu: userPortsWgpu } : undefined;
  const engines = parseTomlStringArray(block, "engines");
  const hub = block.match(/^hub\s*=\s*"([^"]+)"/m)?.[1];
  const dataDir = block.match(/^data_dir\s*=\s*"([^"]+)"/m)?.[1];
  const userDataDir = block.match(/^user_data_dir\s*=\s*"([^"]+)"/m)?.[1];
  const localOnly = /^local_only\s*=\s*true\b/m.test(block);
  const viewerPath = block.match(/^viewer_path\s*=\s*"([^"]+)"/m)?.[1];
  const nativeHost = parsePlaygroundNativeHostV1(block) as PlaygroundNativeHostV1 | undefined;
  const nativeLaunchPolicy=block.match(/^nativeLaunchPolicy\s*=\s*"([^"]+)"/m)?.[1];
  const mcpHost = parsePlaygroundNativeHostV1(block,"mcpHost") as PlaygroundNativeHostV1 | undefined;
  return { variant, ...(catalogDefault === undefined ? {} : { catalogDefault }), pluginId, ...(guests === undefined ? {} : { guests }), cratePath,
    ...(app === undefined ? {} : { app }),
    ...(brand === undefined ? {} : { brand }),
    ...(devContribution === undefined ? {} : { devContribution }),
    ...(compositionConfigPath === undefined ? {} : { compositionConfigPath }),
    ...(distDir === undefined ? {} : { distDir }),
    aliases, ports: { react: Number(react), wgpu: Number(wgpu) }, ...(userPorts ? { userPorts } : {}), ...(hub ? { hub } : {}), ...(dataDir ? { dataDir } : {}), ...(userDataDir ? { userDataDir } : {}), ...(localOnly ? { localOnly } : {}), ...(viewerPath ? { viewerPath } : {}), examples: [], engines, assets: [], ...(nativeHost ? {nativeHost} : {}),...(nativeLaunchPolicy?{nativeLaunchPolicy}:{}),...(mcpHost ? {mcpHost} : {}) };
}

/** 🗂️ Parses every `[[package.metadata.semio.assets]]` row for one crate manifest. */
export function parseAssetsForCrate(manifestPath: string, repoRoot: string, view?: RegistryCatalogInputView): AssetSpecRow[] {
  const path = relative(repoRoot, manifestPath).replaceAll("\\", "/");
  if (view ? view.kind(path) === null : !existsSync(manifestPath)) return [];
  const text = view ? view.readText(path) : readFileSync(manifestPath, "utf8");
  const blocks = tomlBlocksAfterHeader(text.split("\n"), (line) => line === "[[package.metadata.semio.assets]]");
  const rows: AssetSpecRow[] = [];
  for (const blockLines of blocks) {
    const block = blockLines.join("\n");
    const kind = block.match(/^kind\s*=\s*"([^"]+)"/m)?.[1] as AssetSpecRow["kind"] | undefined;
    const route = block.match(/^route\s*=\s*"([^"]+)"/m)?.[1];
    if (kind === "tile-proxy") {
      const authored = runtimeParseTomlV1(block) as Record<string, unknown>;
      const { app, maxZoom, staticDelivery, ...transport } = authored;
      const spec = parseTileProxyAssetSpecV1(transport);
      if (app !== undefined && (typeof app !== "string" || app.length === 0)) throw Error(`Invalid tile asset app in ${path}`);
      if (maxZoom !== undefined && (typeof maxZoom !== "number" || !Number.isInteger(maxZoom) || maxZoom < 0 || maxZoom > 30)) throw Error(`Invalid tile asset maxZoom in ${path}`);
      if (staticDelivery !== undefined && staticDelivery !== "copy" && staticDelivery !== "direct") throw Error(`Invalid tile asset staticDelivery in ${path}`);
      rows.push({ ...spec, ...(app === undefined ? {} : { app: app as string }), ...(maxZoom === undefined ? {} : { maxZoom: maxZoom as number }), ...(staticDelivery === undefined ? {} : { staticDelivery: staticDelivery as "copy" | "direct" }) });
      continue;
    }
    if (!kind || !route) {
      continue;
    }
    const app = block.match(/^app\s*=\s*"([^"]+)"/m)?.[1];
    const upstream = block.match(/^upstream\s*=\s*"([^"]+)"/m)?.[1];
    const cache = block.match(/^cache\s*=\s*"([^"]+)"/m)?.[1];
    const root = block.match(/^root\s*=\s*"([^"]+)"/m)?.[1];
    const catalog = block.match(/^catalog\s*=\s*"([^"]+)"/m)?.[1];
    if (kind === "mesh-collection") {
      for (const field of block.matchAll(/^([a-z_]+)\s*=/gm)) {
        if (!["kind", "route", "app", "catalog"].includes(field[1]!)) throw new Error(`Unknown mesh asset field ${field[1]} in ${path}`);
      }
    }
    rows.push({
      kind,
      route,
      ...(app ? { app } : {}),
      ...(upstream ? { upstream } : {}),
      ...(cache ? { cache } : {}),
      ...(root ? { root } : {}),
      ...(catalog ? { catalog } : {}),
    });
  }
  return rows;
}

/** ✂️ The variation selector that closes an emoji identity in `exampleSlugPattern` — everything after it is the example id. */
export const EXAMPLE_SLUG_IDENTITY_SEPARATOR = "\uFE0F";

/** 🪪️ The canonical example id of a path slug — the `exampleSlugPattern` tail after the emoji identity, the id `manifest.examples` and `examplesForApp` use. */
export function exampleIdOfSlug(slug: string): string {
  return slug.slice(slug.lastIndexOf(EXAMPLE_SLUG_IDENTITY_SEPARATOR) + 1);
}

/** 🪪️ The example ids one owner descriptor declares for a playground's app — every `manifest.examples` row when the playground names no app. */
export function declaredExampleIdsForPlayground(descriptor: Record<string, unknown> | undefined, app?: string): ReadonlySet<string> | undefined {
  const manifest = descriptor?.manifest as { apps?: readonly { id: string; dialect?: ArtifactDialect }[]; examples?: readonly ManifestExample[] } | undefined;
  if (!manifest) return undefined;
  const examples = manifest.examples ?? [];
  const surface = app === undefined ? undefined : manifest.apps?.find(row => row.id === app);
  const rows = app === undefined ? examples : examplesForApp(examples, surface ?? {});
  return new Set(rows.map(row => row.id));
}

/**
 * 🖼️ Example ids for one playground row: emoji-slug dirs under `🗿️artifacts/<a>/📚️examples/` and
 * every `👁️viewer`/`✏️editor` surface's `📚️examples/` that carry a definition leaf, narrowed to the
 * examples this playground's own app declares. One crate serves several apps (`puzzle` ships 2d/3d/5d
 * from one crate), so the membership scan alone advertises a sibling app's examples and test-only
 * surface fixtures; the owner descriptor is the app's own declaration, so it decides whenever it
 * carries one. The catalog emits the canonical plain id ({@link exampleIdOfSlug}), never the emoji
 * path slug.
 */
export function discoverExamplesForPlayground(repoRoot: string, cratePath: string, declared: ReadonlySet<string> | undefined, view?: RegistryCatalogInputView): string[] {
  const ids = registryExampleCatalog(repoRoot, cratePath, TAXONOMY, view).map(exampleIdOfSlug);
  return [...new Set(declared === undefined ? ids : ids.filter((id) => declared.has(id)))];
}

/** 👁️ The viewer-role browser path of a variant whose composition registers its artifact viewer; an explicit `viewer_path` always wins. */
export function derivedViewerPathV1(entry: PlaygroundEntry, repoRoot: string, view?: RegistryCatalogInputView): string | undefined {
  const id = entry.app?.match(/^s\.([^.]+)\.([^@]+)@/);
  if (!id) return undefined;
  const source = posix.join(entry.cratePath, "../../../🦀️.rs");
  const text = view ? (view.kind(source) === null ? undefined : view.readText(source)) : existsSync(join(repoRoot, source)) ? readFileSync(join(repoRoot, source), "utf8") : undefined;
  const identity = `${id[1]!.replaceAll("-", "_")}_${id[2]!.replaceAll("-", "_")}`.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const registered = new RegExp(`\\.registered::<semio_hub_${identity}_viewer_registration::[A-Za-z0-9_]+>`);
  const viewer = new RegExp(`\\.viewer::<semio_s_artifact_${identity}[:_]`);
  return text !== undefined && (registered.test(text) || viewer.test(text)) ? `/?plugin=${entry.variant}&role=viewer` : undefined;
}

export function parsePlaygroundsForCrate(manifestPath: string, pluginId: string, cratePath: string, repoRoot: string, view?: RegistryCatalogInputView): PlaygroundEntry[] {
  const text = view ? view.readText(relative(repoRoot, manifestPath).replaceAll("\\", "/")) : readFileSync(manifestPath, "utf8");
  const blocks = tomlBlocksAfterHeader(text.split("\n"), (line) => line === "[[package.metadata.semio.playground]]");
  const entries: PlaygroundEntry[] = [];
  for (const block of blocks) {
    const entry = parsePlaygroundBlock(block.join("\n"), pluginId, cratePath);
    const viewerPath = entry ? entry.viewerPath ?? derivedViewerPathV1(entry, repoRoot, view) : undefined;
    if (entry) entries.push({...entry,...(viewerPath ? { viewerPath } : {}),...(entry.nativeHost?{nativeHost:admitPlaygroundNativeHostV1(entry.nativeHost,view?nativeHostTextSourceViewV1(view):nativeHostFilesystemViewV1(repoRoot))}:{}),...(entry.mcpHost?{mcpHost:admitPlaygroundNativeHostV1(entry.mcpHost,view?nativeHostTextSourceViewV1(view):nativeHostFilesystemViewV1(repoRoot))}:{})});
  }
  return entries;
}

/** 🕹️ Scans every plugin/module crate for `[[package.metadata.semio.playground]]` rows and flattens them into one repo-wide catalog. */
export function generatePlaygroundRegistry(repoRoot = findWorkspaceRoot(), options: GeneratePluginRegistryOptions = {}): PlaygroundEntry[] {
  const view = options.view ?? registryCatalogInputView(repoRoot, TAXONOMY);
  return projectPlaygroundRegistryV1(repoRoot, generatePluginRegistry(repoRoot, { ...options, view }), view);
}

/** 🪞️ Projects authored playground rows from the same admitted entries used by component selection. */
export function projectPlaygroundRegistryV1(repoRoot: string, entries: readonly DeployedRegistryEntryV1[], view: RegistryCatalogInputView): PlaygroundEntry[] {
  const playgrounds: PlaygroundEntry[] = [];
  for (const entry of entries) {
    const manifestPath = join(repoRoot, entry.cratePath, "Cargo.toml");
    const rows = parsePlaygroundsForCrate(manifestPath, entry.pluginId, entry.cratePath, repoRoot, view);
    if (rows.length === 0) continue;
    const crateAssets = parseAssetsForCrate(manifestPath, repoRoot, view);
    const descriptor = readDescriptorJson(repoRoot, entry.cratePath, view);
    for (const playground of rows) {
      const assets = crateAssets.filter((asset) => asset.app === undefined || asset.app === playground.app);
      const declared = declaredExampleIdsForPlayground(descriptor, playground.app);
      playgrounds.push({ ...playground, examples: discoverExamplesForPlayground(repoRoot, entry.cratePath, declared, view), assets });
    }
  }
  for (const [i, row] of playgrounds.entries()) {
    if (!row.brand || row.examples.length > 0) continue;
    const donor = playgrounds.find((other) => other !== row && other.cratePath === row.cratePath && other.app === row.app && other.examples.length > 0);
    if (donor) playgrounds[i] = { ...row, examples: donor.examples, engines: row.engines.length > 0 ? row.engines : donor.engines };
  }
  playgrounds.sort((a, b) => a.variant.localeCompare(b.variant));
  return playgrounds;
}

/** 🧷️ Source-only playground rows of withheld plugins: every declared variant stays runnable — the path to re-describing —
 * while the dev catalog withholds a stale-channel plugin. */
export function generateWithheldPlaygroundRegistry(repoRoot: string, diagnostics: readonly RegistryChannelDiagnosticV1[], view: RegistryCatalogInputView = registryCatalogInputView(repoRoot, TAXONOMY)): PlaygroundEntry[] {
  return diagnostics.flatMap(({ pluginId, cratePath }) => {
    const manifestPath = join(repoRoot, cratePath, "Cargo.toml");
    const crateAssets = parseAssetsForCrate(manifestPath, repoRoot, view);
    return parsePlaygroundsForCrate(manifestPath, pluginId, cratePath, repoRoot, view).map((playground) => ({ ...playground, examples: discoverExamplesForPlayground(repoRoot, cratePath, undefined, view), assets: crateAssets.filter((asset) => asset.app === undefined || asset.app === playground.app) }));
  });
}
