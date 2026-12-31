import { siteStorageDefinesV1, type SiteStorageV1 } from "../../🚚️distribution/🐚️shell-environment/🟦️.ts";
import {preparedLayoutListenerPluginV1} from "../../🔌️vite-plugins/🧾️serve-receipt/📸️layout.ts";
import { BOOT_READY_SHELL } from "../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import {OWNED_CAD_SERVE_NONCE_ENV_V1,ownedCadServeReceiptPluginV1} from "../../🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";
import type {SourceCutProductIdentityV1} from "../../♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import type { ShellBrand } from "@semio-tech/framework";
import type { OwnedBuildConfig } from "../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import type { AssetDeliveryProviderV1, AssetDeliveryDeclarationV1 } from "../../../../../../🔨️modules/🖼️assets/📦️packages/🟦️typescript/🔍️resolver/🧭️dispatch/🟦️.ts";
import type { DeployedRegistryEntryV1 } from "../../../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import type { PlaygroundEntry } from "../../../🔌️plugin/📇️registry/🎮️playground/📋️contract/🟦️.ts";
import type { ActivationReceipt } from "../../♻️activation/🟦️.ts";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE, moduleDirectoryName, MODULE_VENDOR_DIRECTORY, MODULE_SHARD_DIRECTORY, componentOwnerRootV1, type ModuleDirectory } from "../../../🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";
import { isHostPlaygroundFilter } from "../../../🔌️plugin/📇️registry/🟦️.ts";
import { semioLocalHubSessionVitePlugin, semioDescriptorRouteGuardVitePlugin, semioServiceWorkerScopeVitePlugin, semioRuntimeChannelV1 } from "../../🔌️vite-plugins/🟦️.ts";
import { devStreamMuxServer } from "../../🔌️vite-plugins/🔀️stream-mux-server/🟦️.ts";
import { semioProductionTestBoundaryVitePlugin } from "../../🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";
import { semioBackboneVitePlugin } from "../../🔌️vite-plugins/🧱️backbone-vite-plugin/🟦️.ts";
import type { ActivationVitePluginOptions } from "../../🔌️vite-plugins/🚀️activation-vite-plugin/🧬️options/🟦️.ts";
import { drawPagesSourceWitnessV2 } from "../../🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts";
import { ownedSourceVitePlugins } from "../../🔌️vite-plugins/🧷️owned-source-vite-plugin/🟦️.ts";
import { semioBlobVitePlugin } from "../../🔌️vite-plugins/🫧️blob-vite-plugin/🟦️.ts";
import { semioPlaygroundReactRefreshCoherenceVitePlugin, semioSourceFreshnessVitePlugins } from "../../🔌️vite-plugins/🔖️source-freshness/🟦️.ts";
import { semioAgentBridgeRendezvousVitePlugin } from "../../🔌️vite-plugins/🛰️agent-bridge-rendezvous/🟦️.ts";
import { semioAgentCredentialInstallVitePlugin } from "../../🔌️vite-plugins/🔐️agent-credential-install/🟦️.ts";
import { distributionEngineModulesV1 } from "../../🚚️distribution/🧩️engines/🟦️.ts";
import { declaredEnginesV1, omittedEnginesV1, selectedEngineDeliveryV1 } from "../../⚙️engine/🧭️omission/🟦️.ts";
import { omittedEnginesVitePluginV1 } from "../../⚙️engine/🧭️omission/🌐️vite/🟦️.ts";
import { playgroundOptimizerEntryV1 } from "./📥️entry/🟦️.ts";
import { activeRendererPathV1 } from "./🖥️renderer.ts";
import {frameworkOsViteServeAllowV1} from "./📥️artifacts/🌐️allow/🟦️.ts";
export {frameworkOsViteServeAllowV1} from "./📥️artifacts/🌐️allow/🟦️.ts";

export type FrameworkOsDevBuildInventoryV1 = { readonly plugins: readonly DeployedRegistryEntryV1[]; readonly extensions: readonly DeployedRegistryEntryV1[]; readonly playgrounds: readonly (Omit<PlaygroundEntry,"assets"> & { readonly assets: readonly AssetDeliveryDeclarationV1[] })[]; readonly moduleDirectories: readonly ModuleDirectory[]; readonly assetProviders: readonly AssetDeliveryProviderV1[]; readonly defaultVariant?: string;readonly browserHost?:()=>Readonly<{moduleRoot:string;activationRoot:string;extensionsRoot:string}>|undefined;readonly activation?:()=>ActivationReceipt|undefined };

/** 📦️ Config-shaped graph: the heavy build owners load once, at config-resolve time, through one opaque dynamic import (esbuild does not follow a computed specifier),
 * so Vite's native config parse/watch set stays inside the declared module bound (see fixtures config-graph). */
const loadBuildOwners = (): Promise<typeof import("./🏭️build-owners/🟦️.ts")> => import(new URL("./🏭️build-owners/🟦️.ts", import.meta.url).href);

const configDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");
const playDir = path.resolve(configDir, "../..");
const repoRoot = path.resolve(playDir, "../../../../..");
/** 🏪️ Declares whether this deployment owns a live extension Store. */
export function extensionStoreDeploymentCapabilityPlugin(command: "serve" | "build") {
  return { name: "extension-store-deployment-capability", transformIndexHtml: () => [{ tag: "meta", attrs: { name: "semio-extension-store", content: command === "serve" ? "configured" : "static" }, injectTo: "head" as const }] };
}

/** 🏗️ Builds a neutral shell using entry points and brands supplied by its owner. */
export function createFrameworkOsDevConfig(options: { readonly inventory: FrameworkOsDevBuildInventoryV1; readonly brands: readonly ShellBrand[]; readonly browserEntry: string; readonly site?: SiteStorageV1; readonly browserSessionFactories:readonly Readonly<{module:string;engine:string}>[];readonly sourceCut?:SourceCutProductIdentityV1; readonly engines?: readonly string[]; readonly referencedAssets?: boolean; readonly omitUndeclaredGraph?: boolean; readonly localCatalogModule?: string; readonly localInventory?: (root: string) => FrameworkOsDevBuildInventoryV1; readonly activationVitePlugin?: (options: ActivationVitePluginOptions) => NonNullable<OwnedBuildConfig["plugins"]>[number] }) {
return async ({ command, mode }: { readonly command: "build" | "serve"; readonly mode: string }): Promise<OwnedBuildConfig> => {
if (command === "serve" && options.activationVitePlugin === undefined) throw Error("Serve activation plugin required");
const { frameworkOsEngineDeliveriesV1, frameworkOsSelectedEngineDeliveriesV1, frameworkOsEnginePackageNameV1, frameworkOsEngineFacetV1, frameworkOsViteArtifactPathsV1, managedWasmPackagesVitePluginV1, flowBrowserDeliveryV1, runtimeAssetDeliveries, repositoryCachePartitionRootDataV1, canonicalWasmBuildVitePlugin, builtPluginModulesRootIn, developmentRuntimeRoot, playgroundSessionOutputPath, playgroundSessionViteAlias, playgroundSessionsRootV1, readActivationReceipt, serveInstanceRootsV1, buildModePolicy, readBuildMode, viteCacheDirectory, createAssetBuildPluginsV1, resolveAssetDeliveryModeV1, requirePlaygroundVariant, resolveShellBrandById, uiReactBuildPlugin, uiTailwindBuildPlugins, PREVIEW2_VENDOR_RELATIVE, packageAssetDeliveries, productionBrowserArtifactsVitePlugin, selectProductionBrowserComponents, DISTRIBUTION_LAYOUT, distributionLayoutForModeV1, distributionLayoutForVariantV1, distributionChunkName, distributionAssetName, distributionSourceName, playgroundFlowWasmDevStubPlugin, playgroundSceneHostOptimizeDeps, playgroundSceneHostResolveAliases, semioBrandHtmlVitePlugins, semioEmojiIndexHtmlVitePlugin, semioHostHtmlVitePlugin, semioViteBuild, staticDirMountVitePlugins, staticDirVitePlugin, semioAssetsVitePlugin, semioReferencedAssetsVitePlugin, semioServeCloseVitePlugin, semioExtensionStoreVitePlugin } = await loadBuildOwners();
const sourceEngineFacet=frameworkOsEngineFacetV1(options.browserSessionFactories);

const renderer = process.env.SEMIO_RENDERER ?? "react";
const plugin = requirePlaygroundVariant(process.env.SEMIO_PLUGIN ?? process.env.PLAYGROUND_APP_KIND ?? options.inventory.defaultVariant ?? "framework-empty");
const buildMode = readBuildMode(mode), profile = buildMode;
if (command !== "serve" && options.sourceCut !== undefined) throw Error("Source-cut product data is only valid for a development serve");
const cutChannel = command === "serve" ? semioRuntimeChannelV1("playground-cut-v1") : undefined;
const cutData = cutChannel === undefined ? undefined : await (await import(new URL("../../♻️activation/📂️paths/📸️source-cut/🌐️channel/🟦️.ts", import.meta.url).href)).readSourceCutViteChannelV1(cutChannel, repoRoot);
const sourceCut = cutData===undefined?undefined:Object.freeze({version:1 as const,sourceDigest:cutData.sourceDigest});
if (options.sourceCut !== undefined && (sourceCut === undefined || options.sourceCut.sourceDigest !== sourceCut.sourceDigest)) throw Error("Authenticated matching Vite source cut required");
const cutDemand = sourceCut === undefined ? undefined : (await import(new URL("../../🔌️vite-plugins/🚀️activation-vite-plugin/📨️demand/🟦️.ts",import.meta.url).href)).requireCutDemandV1(semioRuntimeChannelV1("semio-component-demand-v1"));
const workspaceRoot = cutData?.workspaceRoot ?? repoRoot;
const products = repositoryCachePartitionRootDataV1(workspaceRoot, "products");
const cutPaths = await import(new URL("../../♻️activation/📂️paths/📸️source-cut/🟦️.ts", import.meta.url).href);
const productsRoot = sourceCut === undefined ? await cutPaths.ownedSourceProductsRootV1(products, repoRoot) : cutPaths.sourceCutProductsRootV1(products, sourceCut);
const localSite = process.env.SEMIO_LOCAL_SITE === "1";
const localCatalog = localSite && (options.localCatalogModule !== undefined || options.localInventory !== undefined);
const localSiteSessionRoot = command === "build" && localSite
  ? (await import(new URL("../../🚚️distribution/🌐️static-site/🧭️selection/🟦️.ts", import.meta.url).href))
      .localSiteCatalogRootV1(productsRoot, plugin, renderer, buildMode, process.env.SEMIO_PLUGIN_CATALOG, process.env.S_HUB_URL)
  : undefined;
if (localCatalog && (!localSiteSessionRoot || process.env.SEMIO_STATIC_SITE !== "1" || !options.localCatalogModule || !options.localInventory)) throw Error("Local-site distribution and catalog consumer required");
const { plugins, extensions, playgrounds, moduleDirectories, assetProviders } = localCatalog ? options.localInventory!(localSiteSessionRoot!) : options.inventory;
const omittedEngines=omittedEnginesV1(declaredEnginesV1(process.env) ?? options.engines, options.omitUndeclaredGraph);
const flowDelivery=selectedEngineDeliveryV1(omittedEngines,"flow",()=>flowBrowserDeliveryV1(repoRoot,productsRoot,{version:1,mode:buildMode,command:process.env.SEMIO_STATIC_SITE==="1"?"serve":command}));
const engineDeliveries=(renderer==="wgpu"?[]:frameworkOsEngineDeliveriesV1(productsRoot,{version:1,mode:buildMode,facet:command==="build"?(sourceEngineFacet==="renderer"?"renderer":"distribution"):cutData?.engineFacet==="renderer"?"renderer":sourceEngineFacet})).filter(row=>!(omittedEngines as readonly string[]).includes(row.id));
const puzzleDelivery=command==="serve"&&renderer==="react"?engineDeliveries.find(row=>row.id==="puzzle"):undefined;
const lazyChannel=puzzleDelivery===undefined?undefined:semioRuntimeChannelV1("puzzle-wasm-v1");
const lazyPuzzle=lazyChannel===undefined?undefined:(await import(new URL("../../🔌️vite-plugins/🕸️lazy-engine/🟦️.ts",import.meta.url).href)).lazyEngineVitePluginV1(lazyChannel,puzzleDelivery!.root);
const managedEngineDeliveries=[...engineDeliveries.filter(row=>!lazyPuzzle||row.id!=="puzzle"),...frameworkOsSelectedEngineDeliveriesV1(productsRoot,{version:1,mode:buildMode,variant:plugin})];
const stagedInputs = frameworkOsViteArtifactPathsV1(productsRoot, buildMode);
const rendererModulesDir = stagedInputs.renderer.directory;
const distributionLayout = command === "build" && process.env.SEMIO_STATIC_SITE !== "1" ? (await loadBuildOwners()).distributionLayoutWithBrowserEntryV1(distributionLayoutForVariantV1(repoRoot, productsRoot, buildMode, plugin), repoRoot, options.browserEntry) : undefined;
const runtimeRoot = developmentRuntimeRoot(workspaceRoot, plugin, profile, "react", sourceCut);
const serveInstance = command === "serve" ? serveInstanceRootsV1(workspaceRoot, profile, process.env, sourceCut) : undefined;
const testBrowserHost = command === "serve" ? options.inventory.browserHost?.() ?? serveInstance : undefined;
const receiptDirectory = testBrowserHost?.activationRoot ?? path.join(runtimeRoot, "activation");
const extensionGate = command === "serve" ? (await import(new URL("../../🔌️vite-plugins/🚀️activation-vite-plugin/🛡️extension-route/🟦️.ts", import.meta.url).href)).createExtensionPublicationGateV1() : undefined;
const activated = command === "serve" ? (options.inventory.activation?.() ?? readActivationReceipt(receiptDirectory)) : undefined;
const pluginModulesDir = testBrowserHost?.moduleRoot ?? builtPluginModulesRootIn(workspaceRoot, buildMode, sourceCut);
const installedExtensionsDir = command === "build" ? pluginModulesDir : testBrowserHost ? testBrowserHost.extensionsRoot : path.join(runtimeRoot, "extensions");
const fontsDir = stagedInputs.fonts;
const sessionRoot = playgroundSessionsRootV1(workspaceRoot, buildMode, sourceCut);
const ordinarySessionAlias = playgroundSessionViteAlias(sessionRoot, plugin);
const sessionAlias = localSiteSessionRoot === undefined
  ? ordinarySessionAlias
  : { ...ordinarySessionAlias, replacement: playgroundSessionOutputPath(localSiteSessionRoot) };
const sessionPath = sessionAlias.replacement;
const playgroundTarget = playgrounds.find((target) => target.variant === plugin || target.aliases.includes(plugin));
const brandId = process.env.SEMIO_BRAND ?? playgroundTarget?.brand;
const brand = resolveShellBrandById(options.brands, brandId);
const playgroundDistDir = playgroundTarget?.distDir;
const distributionSource = (source: string) => distributionSourceName(repoRoot, playDir, source);
const distributionRollupOutput = process.env.SEMIO_STATIC_SITE === "1" ? { entryFileNames: "assets/entry-[hash].js", chunkFileNames: "assets/chunk-[hash].js", assetFileNames: "assets/asset-[hash][extname]" } : distributionLayout && {
  entryFileNames: (chunk: { facadeModuleId: string | null; moduleIds: string[] }) => distributionChunkName(distributionLayout, { facadeModuleId: chunk.facadeModuleId === null ? null : distributionSource(chunk.facadeModuleId), moduleIds: chunk.moduleIds.map(distributionSource) }),
  chunkFileNames: (chunk: { facadeModuleId: string | null; moduleIds: string[] }) => distributionChunkName(distributionLayout, { facadeModuleId: chunk.facadeModuleId === null ? null : distributionSource(chunk.facadeModuleId), moduleIds: chunk.moduleIds.map(distributionSource) }),
  assetFileNames: (asset: { originalFileNames: string[]; names: string[] }) => distributionAssetName(distributionLayout, { originalFileNames: asset.originalFileNames.map(distributionSource), names: asset.names }),
};

//#region 🔖️RegistryDrivenAssetsAndEngines
/** 🔌️ Keeps lazy engine imports out of eager optimization; selected playground metadata owns compilation prerequisites. */
const FRAMEWORK_ENGINE_OPTIMIZE_DEPS_EXCLUDE = ["@semio-tech/framework-surface-rs", "@semio-tech/framework-os-node-graph-rs", "@semio-tech/framework-editor-rs", "@semio-tech/puzzle-wasm", "@semio-tech/flow-core"];

const registryEngineOptimizeDepsExclude = [...new Set(playgrounds.filter((target) => target.variant === plugin).flatMap((target) => target.engines))].map(owner=>frameworkOsEnginePackageNameV1(path.relative(repoRoot,path.resolve(repoRoot,owner)).replaceAll("\\","/")));

/** 🗄️ Isolates dependency-optimizer state for concurrent playground variants, renderers and
 * profiles under the ONE shared cache root, so disk is bounded by build history rather than by
 * `node_modules`. The profile belongs in the key: a `dev` and a `release` serve of the same variant run
 * side by side, and sharing one `deps/` directory means whichever re-optimizes last rewrites the modules
 * the other has already handed to a browser. */
const playgroundCacheDir = viteCacheDirectory(workspaceRoot, { ...process.env, SEMIO_BUILD_MODE: readBuildMode(mode) });

const optimizerToolsExclude = ["playwright", "playwright-core", "chromium-bidi", "fsevents", "@testing-library/react", "@testing-library/user-event", "fast-check", "typescript"];

/** 🗂️ The active playground's declared asset needs — every playground's assets when unfiltered
 * (the "s" studio hub can open any app, so it needs every app's dev-time asset routes available), else
 * just the resolved variant's own `assets` row. */
const hostPlayground = isHostPlaygroundFilter(plugin, playgrounds, [...plugins, ...extensions]);
const resolvedPlaygroundAssets = hostPlayground ? playgrounds.flatMap((target) => target.assets) : (playgrounds.find((target) => target.variant === plugin)?.assets ?? []);

/** 🔌️ The wasm plugin crate(s) a production build's `dist/🔌️plugin-modules/` needs to actually ship
 * — the "s" studio hub can open any app so it needs every built plugin crate; a single-variant build
 * (e.g. the Aggregator's "aggregator" → `puzzle`) needs only its own, plus the shared `🪞️vendor` shim
 * dependencies. Unknown identities are rejected before selecting physical copy roots. */
const resolvedPluginId = playgrounds.find((target) => target.variant === plugin || target.aliases.includes(plugin))?.pluginId;
if (!resolvedPluginId) throw new Error(`Unknown playground module identity: ${plugin}`);
const linkedHubGuards = process.env.SEMIO_DEV_MODULE_SOURCE === undefined ? [] : await (async()=>{
  const {linkedHubModuleRouteV1,linkedHubModuleGuardV1,DEV_MODULE_SOURCE_ENV_V1}=await import(new URL("../../🔌️vite-plugins/🔗️hub-source/🟦️.ts",import.meta.url).href);
  const route=linkedHubModuleRouteV1(process.env[DEV_MODULE_SOURCE_ENV_V1],command,process.env.S_HUB_URL,process.env.S_LOCAL_ONLY,moduleDirectoryName(resolvedPluginId,moduleDirectories));
  if(route===undefined)return [];
  const names=extensions.filter(row=>row.extends===resolvedPluginId).map(row=>moduleDirectoryName(row.pluginId,moduleDirectories));
  return [route,...names.flatMap(name=>[`${MODULE_PLUGIN_ROUTE}/${name}`,`${MODULE_EXTENSION_ROUTE}/${name}`])].map(linkedHubModuleGuardV1);
})();
const extensionIds = new Set(extensions.map((target) => target.pluginId));
const productionComponents = command === "build" ? selectProductionBrowserComponents((await import(pathToFileURL(sessionPath).href)).PLAYGROUND_SESSION, plugin, resolvedPluginId, [...plugins, ...extensions], buildMode) : undefined;
if (localCatalog && productionComponents?.components.length !== plugins.length + extensions.length) throw Error("Exact local-site component inventory required");
const pluginModuleDirNames = [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY, ...(activated?.plugins ?? []).filter((row) => !extensionIds.has(row.pluginId)).map((row) => moduleDirectoryName(row.pluginId, moduleDirectories))];

/** 🔎️ The components the activation-receipt watcher checks for staleness — every declared build
 * target, with the owner tree whose newest source mtime decides whether the staged module is behind (the component crate's owner:
 * its library, its `🧩️component` root and its committed descriptor pair). */
const activationComponents = [...plugins, ...extensions].map((target) => ({
  pluginId: target.pluginId,
  directoryName: moduleDirectoryName(target.pluginId, [target]),
  role: target.role === "extension" ? ("extension" as const) : ("plugin" as const),
  sourceRoot: path.resolve(cutData?.sourceRoot ?? repoRoot, componentOwnerRootV1(target.cratePath)),
  cratePath: target.cratePath,
}));
//#endregion 🔖️RegistryDrivenAssetsAndEngines

const drawWitness = drawPagesSourceWitnessV2(repoRoot, { command, profile, variant: plugin, renderer, staticSite: process.env.SEMIO_STATIC_SITE });
return {
  root: playDir,
  cacheDir: playgroundCacheDir,
  publicDir: path.join(playDir, "public"),
  assetsInclude: ["**/*.wasm"],
  worker: { format: "es" as const, plugins: () => [...(drawWitness ? [drawWitness.worker()] : []), managedWasmPackagesVitePluginV1(managedEngineDeliveries.map(({packageName,root,entry,files,entrypoint})=>({packageName,root,entry,files,entrypoint}))), semioProductionTestBoundaryVitePlugin()], ...(distributionRollupOutput ? { rollupOptions: { output: distributionRollupOutput } } : {}) },
  build: {
    ...semioViteBuild(undefined, buildModePolicy(readBuildMode(mode))),
    outDir: path.join(playDir, DISTRIBUTION_LAYOUT.directory, buildMode),
    assetsDir: DISTRIBUTION_LAYOUT.bundles,
    emptyOutDir: false,
    ...(distributionRollupOutput ? { rollupOptions: { output: distributionRollupOutput } } : {}),
    ...(brand?.distDir ? { outDir: path.join(repoRoot, brand.distDir, buildMode) } : playgroundDistDir ? { outDir: path.join(repoRoot, playgroundDistDir, buildMode) } : {}),
  },
  resolve: {
    alias: [
      { find: "virtual:semio-active-renderer", replacement: activeRendererPathV1(playDir, renderer) },
      ...(localCatalog && options.localCatalogModule ? [{ find: "@semio-tech/s-dev-catalog-ts", replacement: options.localCatalogModule }] : []),
      sessionAlias,
      { find: "virtual:semio-playground-plugins", replacement: path.join(path.dirname(path.dirname(sessionPath)), "🔌️plugins.json") },
      { find: "virtual:semio-playground-variants", replacement: path.join(path.dirname(path.dirname(sessionPath)), "🎠️playgrounds.json") },
      ...playgroundSceneHostResolveAliases(repoRoot),
      { find: /^@semio-tech\/ui-react\/test$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts") },
      { find: /^@semio-tech\/ui-react\/runtime$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts") },
      { find: /^@semio-tech\/ui-react$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/assets$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts") },
      { find: /^@semio-tech\/ui-styling$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript") },
      { find: /^@semio-tech\/canvas-react-renderer$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/infinite-world-r3f$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/framework-renderer-react$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/framework-renderer-wgpu$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript/📚️library/🟦️.ts") },
      { find: /^@semio-tech\/framework$/u, replacement: path.resolve(repoRoot, "./🧰️framework/📦️packages/🟦️typescript/🟦️.ts") },
      { find: /^@semio-tech\/framework-os$/u, replacement: path.resolve(repoRoot, "./🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts") },
      { find: "@semio-tech/framework-surface-board-2d-rs", replacement: path.resolve(repoRoot, "./🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/🕸️bindings") },
      { find: MODULE_PLUGIN_ROUTE, replacement: pluginModulesDir },
      { find: MODULE_EXTENSION_ROUTE, replacement: installedExtensionsDir },
      { find: "/renderer-modules/wgpu", replacement: rendererModulesDir },
    ],
    dedupe: ["react", "react-dom", "three", "@react-three/fiber", "@react-three/drei"],
  },
  server: {
    host: "127.0.0.1",
    port: Number(process.env.S_OS_PORT ?? 6066),
    strictPort: true,
    ...(process.env.SEMIO_VITE_HMR === "0" ? { hmr: false } : {}),
    ...(process.env.S_LOCAL_RELAY_URL
      ? {
          proxy: {
            "/_semio": {
              target: process.env.S_LOCAL_RELAY_URL,
              changeOrigin: false,
              headers: process.env.S_LOCAL_RELAY_SECRET ? { "x-semio-local-relay": process.env.S_LOCAL_RELAY_SECRET } : undefined,
            },
          },
        }
      : process.env.S_HUB_URL
        ? {
            proxy: {
              "/_semio/hub": {
                target: process.env.S_HUB_URL,
                changeOrigin: false,
                ws: true,
                rewrite: (requestPath: string) => requestPath.replace(/^\/_semio\/hub/u, ""),
              },
            },
          }
        : {}),
    fs: { allow: frameworkOsViteServeAllowV1([repoRoot, pluginModulesDir, installedExtensionsDir, rendererModulesDir],managedEngineDeliveries,flowDelivery) },
    watch: null,
  },
  plugins: [
      ...(drawWitness ? [drawWitness.main] : []),
      omittedEnginesVitePluginV1(omittedEngines, distributionEngineModulesV1(productsRoot, buildMode)),
      ...ownedSourceVitePlugins(repoRoot, process.env.SEMIO_OWNED_SOURCE_SNAPSHOT),
      ...(lazyPuzzle?[lazyPuzzle]:[]),
      managedWasmPackagesVitePluginV1(managedEngineDeliveries.map(({packageName,root,entry,files,entrypoint})=>({packageName,root,entry,files,entrypoint}))),
      canonicalWasmBuildVitePlugin(repoRoot, readBuildMode(mode)),
    semioServeCloseVitePlugin(),
    ...(renderer === "wgpu" ? staticDirMountVitePlugins(repoRoot, [
      { kind: "static-dir", route: "/🎞️frame-worker.js", root: "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🤖️generated" },
      { kind: "static-dir", route: "/renderer-modules/wgpu", root: rendererModulesDir },
    ]) : []),
    semioProductionTestBoundaryVitePlugin(),
    ...semioHostHtmlVitePlugin(repoRoot, {
      title: `semio · ${plugin}`,
      entry: options.browserEntry,
      boot: { requirements: ["webassembly", "jspi", "workers", "decompression", "webgl2", "secure-context"], ready: BOOT_READY_SHELL },
    }),
    semioEmojiIndexHtmlVitePlugin(playDir),
    extensionStoreDeploymentCapabilityPlugin(command),
    playgroundFlowWasmDevStubPlugin(repoRoot,flowDelivery),
    semioServiceWorkerScopeVitePlugin(),
    ...linkedHubGuards,
    semioDescriptorRouteGuardVitePlugin([
      { route: MODULE_PLUGIN_ROUTE, root: pluginModulesDir, directoryNames: new Set(plugins.filter((target) => target.role === "plugin").map((target) => moduleDirectoryName(target.pluginId, [target]))) },
      { route: MODULE_EXTENSION_ROUTE, root: installedExtensionsDir, directoryNames: new Set(extensions.map((target) => moduleDirectoryName(target.pluginId, [target]))) },
    ]),
    semioBackboneVitePlugin(),
    semioBlobVitePlugin(),
    semioAgentBridgeRendezvousVitePlugin({ shellKind: "react" }),
    semioAgentCredentialInstallVitePlugin({ repoRoot }),
    semioLocalHubSessionVitePlugin(),
    ...(command === "serve" && plugin === "layout" && profile === "release" && cutChannel && sourceCut ? [preparedLayoutListenerPluginV1(cutChannel.secret,{sourceDigest:sourceCut.sourceDigest,activation:activated ?? (()=>{throw Error("Layout activation receipt required");})(),...process.env.S_HUB_URL ? {hubOrigin:process.env.S_HUB_URL} : {}})] : []),
    ...(command === "serve" && process.env[OWNED_CAD_SERVE_NONCE_ENV_V1] ? [ownedCadServeReceiptPluginV1(process.env[OWNED_CAD_SERVE_NONCE_ENV_V1]!,renderer,activated ?? (()=>{throw Error("CAD activation receipt required");})())] : []),
    ...(command === "serve" ? [...semioSourceFreshnessVitePlugins({ repoRoot }), options.activationVitePlugin!({ receiptDirectory, extensionGate, playRoot: playDir, supportFontRoot: fontsDir, sharedReceiptDirectory: path.join(runtimeRoot, "activation"), moduleRoot: pluginModulesDir, ...(cutDemand && cutData && cutChannel ? {cutDemand,cutChannel,cutDigest:cutData.sourceDigest,cutSourceRoot:cutData.sourceRoot} : {}), ...serveInstance ? { instance: { variant: plugin, profile, activation: serveInstance.activationRoot, modules: serveInstance.moduleRoot, sourceModuleRoot: builtPluginModulesRootIn(workspaceRoot, buildMode, sourceCut) } } : {}, installRoot: installedExtensionsDir, components: activationComponents, prefetchMissingComponents: false }), semioExtensionStoreVitePlugin({ installRoot: installedExtensionsDir, repoRoot, mutate: work => extensionGate!.write(work), streams: devStreamMuxServer })] : []),
    ...(options.referencedAssets ? semioReferencedAssetsVitePlugin(repoRoot) : semioAssetsVitePlugin(repoRoot)),
    ...(productionComponents ? [productionBrowserArtifactsVitePlugin(repoRoot, productionComponents)] : staticDirMountVitePlugins(repoRoot, [
      ...pluginModuleDirNames.map((name) => ({ kind: "static-dir" as const, route: `${MODULE_PLUGIN_ROUTE}/${name}`, root: path.relative(repoRoot, path.join(pluginModulesDir, name)) })),
      { kind: "static-dir", route: `${MODULE_PLUGIN_ROUTE}/${MODULE_VENDOR_DIRECTORY}`, root: path.relative(repoRoot, fontsDir) },
      { kind: "static-dir", route: MODULE_EXTENSION_ROUTE, root: path.relative(repoRoot, installedExtensionsDir) },
      ...runtimeAssetDeliveries(),
      ...packageAssetDeliveries(),
    ])),
    ...(brand?.assetsDir ? staticDirVitePlugin(repoRoot, { kind: "static-dir", route: `/${brand.assetsDir}`, root: brand.assetsDir }) : []),
    ...semioBrandHtmlVitePlugins(repoRoot, brand),
    ...createAssetBuildPluginsV1(repoRoot, resolvedPlaygroundAssets, assetProviders, resolveAssetDeliveryModeV1(process.env.SEMIO_ASSET_SERVE_MODE)),
    ...(renderer === "wgpu" ? uiTailwindBuildPlugins() : [uiReactBuildPlugin(), semioPlaygroundReactRefreshCoherenceVitePlugin(), ...uiTailwindBuildPlugins()]),
  ],
  optimizeDeps: {
    entries: [playgroundOptimizerEntryV1(playDir, options.browserEntry)],
    ...playgroundSceneHostOptimizeDeps({
      exclude: [...optimizerToolsExclude, ...(renderer === "wgpu" ? ["@semio-tech/framework-renderer-react"] : []), ...FRAMEWORK_ENGINE_OPTIMIZE_DEPS_EXCLUDE, ...registryEngineOptimizeDepsExclude],
    }),
  },
  define: {
    "import.meta.vitest": "undefined",
    "import.meta.env.VITE_SEMIO_PLUGIN": JSON.stringify(plugin),
    "import.meta.env.VITE_SEMIO_RENDERER": JSON.stringify(renderer),
    "import.meta.env.VITE_SEMIO_BRAND": JSON.stringify(brand?.id ?? ""),
    "import.meta.env.VITE_S_HUB_URL": JSON.stringify(process.env.S_HUB_URL ?? ""),
    ...siteStorageDefinesV1(command, options.site, process.env),
    "import.meta.env.VITE_SEMIO_AGENT_BRIDGE_OFFER": JSON.stringify(command === "serve" ? "1" : ""),
  },
};
};

}

export default createFrameworkOsDevConfig({ inventory: { plugins: [], extensions: [], playgrounds: [], moduleDirectories: [], assetProviders: [] }, brands: [], browserSessionFactories: [], browserEntry: "/🚀️entry/🟦️.ts" });
