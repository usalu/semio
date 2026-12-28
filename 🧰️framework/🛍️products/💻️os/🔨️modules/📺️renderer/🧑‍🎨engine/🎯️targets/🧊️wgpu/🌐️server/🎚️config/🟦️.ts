import {frameworkOsViteArtifactPathsV1} from "@semio-tech/framework-os-dev/builder/vite/artifacts";
import { repositoryCachePartitionRootDataV1 } from "@semio-tech/repo-lib/storage";
import {emptyNativeCatalogV1,readNativeCatalogV1,type NativeCatalogV1} from "@semio-tech/plugin-registry/runtime";
import { resolveAssetDeliveryModeV1 } from "@semio-tech/assets/resolver/dispatch";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createWgpuBrowserConfig } from "../🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, developmentRuntimeRoot, builtPluginModulesRootIn } from "@semio-tech/framework-os-dev/activation";
import { semioAssetsVitePlugin } from "@semio-tech/ui-styling/builder/vite/assets";
import { semioServeCloseVitePlugin } from "@semio-tech/ui-styling/builder/vite/status-serve";
import { semioBackboneVitePlugin } from "@semio-tech/framework-os-dev/vite-plugins/backbone-vite-plugin";
import { semioSourceFreshnessVitePlugins } from "@semio-tech/framework-os-dev/vite-plugins/source-freshness";
import { readBuildMode } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const workspace = resolve(root, "../../../../../../../../..");
/** 🎚️ Selects the server's actual completed build profile. */
export function wgpuCompletedProfileV1(): "prototype" | "release" {
  return readBuildMode(process.env.SEMIO_BUILD_MODE) === "release" ? "release" : "prototype";
}
/** 📂️ Owns the completed native/browser roots shared by server mounts and runtime graph verification. */
export function wgpuCompletedFrameworkRootsV1(profile: "prototype" | "release") {
  return {
    workspace,
    profile,
    moduleRoot: builtPluginModulesRootIn(workspace, profile),
    compilerRoot: frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(workspace, "products"), profile).renderer.directory,
    bootRoot: resolve(root, "../🚀️browser-boot/🤖️generated"),
    libraryRoot: resolve(root, "../🎬️renderer-boot/🤖️generated"),
    workerRoot: resolve(root, "../🎞️frame-worker/🤖️generated"),
    pluginStoreWorkerRoot: resolve(root, "../👷️plugin-store-worker/🤖️generated"),
  };
}
export interface WgpuPreparedProjectionV1 { readonly workspace:string; readonly executionRoot:string; readonly sourceDigest:string; readonly fontsRoot:string; readonly rendererRoot:string; }

export function createCompletedWgpuConfigurationV1(options: { readonly variant: string | undefined; readonly nativeCatalog?: NativeCatalogV1; readonly catalog: import("@semio-tech/framework/plugin-catalog").PluginCatalogRowsV1; readonly assets: readonly import("@semio-tech/assets/resolver/dispatch").AssetDeliveryDeclarationV1[] }, capture?: WgpuCapturedArtifactInputsV1, prepared?: WgpuPreparedProjectionV1, rendererRoot?: string) {
  const variant = options.variant;
  const profile = wgpuCompletedProfileV1();
  if (prepared && (resolve(prepared.executionRoot) !== workspace || !/^[a-f0-9]{64}$/.test(prepared.sourceDigest))) throw Error("Exact held WGPU execution root and source digest required");
  const identity = prepared && {version:1 as const,sourceDigest:prepared.sourceDigest};
  const runtime = developmentRuntimeRoot(prepared?.workspace ?? workspace, variant!, profile, "wgpu", identity);
  const completed = {...wgpuCompletedFrameworkRootsV1(profile), ...(prepared ? {moduleRoot:builtPluginModulesRootIn(prepared.workspace,profile,identity)} : {})};
  const captured = capture ? {
    compilerRoot: capture.rootFor(prepared?.rendererRoot ?? rendererRoot ?? completed.compilerRoot),
    capturedFontsRoot: capture.rootFor(prepared?.fontsRoot ?? frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(workspace, "products"), profile).fonts),
    openCapturedFile: capture.openFile,
  } : {};
  const config = createWgpuBrowserConfig({
    root, variant,
    catalog: options.catalog, nativeCatalog: options.nativeCatalog ?? emptyNativeCatalogV1(),
    ...completed,
    ...captured,
    extensionRoot: join(runtime, "extensions"),
    reloadFile: join(runtime, "activation", ACTIVATION_RECEIPT_FILE),
    assets: options.assets,
    assetServeMode: resolveAssetDeliveryModeV1(process.env.SEMIO_ASSET_SERVE_MODE),
  });
  return { ...config, plugins: [semioServeCloseVitePlugin(), ...config.plugins!, semioBackboneVitePlugin(), ...semioAssetsVitePlugin(workspace), ...semioSourceFreshnessVitePlugins({ repoRoot: workspace })], server: { ...config.server, ...(process.env.S_LOCAL_RELAY_URL ? { proxy: { "/_semio": { target: process.env.S_LOCAL_RELAY_URL, changeOrigin: false, headers: process.env.S_LOCAL_RELAY_SECRET ? { "x-semio-local-relay": process.env.S_LOCAL_RELAY_SECRET } : undefined } } } : {}) } };
}

export interface WgpuCapturedArtifactInputsV1 {
  readonly rootFor: (publishedRoot: string) => string;
  readonly openFile: (path: string) => number | undefined;
}

export function createCapturedWgpuConfigurationV1(capture: WgpuCapturedArtifactInputsV1, variant: string, rendererRoot?: string) {
  return createCompletedWgpuConfigurationV1({ variant, catalog: { version: 1, targets: [], hosts: [], playgrounds: [] }, assets: [] }, capture, undefined, rendererRoot);
}

export function createPreparedWgpuConfigurationV1(capture: WgpuCapturedArtifactInputsV1, variant: string, prepared: WgpuPreparedProjectionV1) {
  return createCompletedWgpuConfigurationV1({ variant, catalog: { version: 1, targets: [], hosts: [], playgrounds: [] }, assets: [] }, capture, prepared);
}

export default () => createCompletedWgpuConfigurationV1({ variant: undefined, catalog: { version: 1, targets: [], hosts: [], playgrounds: [] }, assets: [] });
