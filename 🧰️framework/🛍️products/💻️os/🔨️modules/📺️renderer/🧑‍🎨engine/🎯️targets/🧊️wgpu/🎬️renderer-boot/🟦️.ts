import { readWgpuExtensionStoreCapability } from "../🌐️browser-host/store-capability.ts";
import {emptyNativeCatalogV1,readNativeCatalogV1,type NativeCatalogV1} from "@semio-tech/plugin-registry/runtime";
import type { PickedFileFormatCatalogPortV1 } from "../../../🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import type { PluginCatalogRowsV1 } from "@semio-tech/framework/plugin-catalog";
import { resolveEmbeddedWgpuBoot } from "./🧩️selection/🟦️.ts";
// #region 🧲️Header
/** 🧊️ `@semio-tech/framework-renderer-wgpu` — raw wgpu WASM renderer boot for declarative Rust program UI trees. */
// #endregion 🧲️Header

import { type WgpuBootDefaults, type WgpuBootHub, type WgpuBootLocks } from "../🧭️boot-descriptor/🟦️.ts";
import type {WgpuHubDiscoveryScopeV1} from "../🌐️browser-host/📇️hub-discovery/🟦️.ts";
import { mountWgpuBrowserHost, type WgpuBrowserMount, type WgpuBootProgress } from "../🌐️browser-host/🟦️.ts";
import { Locale } from "@semio-tech/ui-locale-rs/index";
import { publishedModuleUrl } from "@semio-tech/assets/published-page";

/** 🧊️ The embeddable wgpu boot door. Field-for-field React's `FrameworkOsBootOptions`
 * (`🧱️elements/🐚️Shell/🟦️.tsx`), so one call site can swap renderers without dropping options: it
 * used to carry `rootId`/`plugin`/`plugins`/`rendererModuleUrl` alone, which silently discarded
 * `appId`/`appRole`/`locks`/`defaults`/`brand` on this target. Like React's own library door it reads
 * NO `?query=` — an embedder says what it wants — but it does read the one-shot `#semio-broker=` proof
 * the way `🏛️ShellHost/🟦️.tsx` does, because that hash addresses the page, not the mount.
 *
 * `surfaceSessionFactories` is React-only by construction (a JS `AppSurfaceSessionFactory` closure
 * cannot cross into the renderer wasm); the wgpu twin of that seam is the plugin bridge. */
export type FrameworkOsWgpuBootOptions = {
  readonly extensionStoreConfigured?: boolean;
  readonly catalog: PluginCatalogRowsV1;
  readonly nativeCatalog?: NativeCatalogV1;
  readonly rootId?: string;
  readonly plugin?: string;
  readonly plugins?: readonly { readonly pluginId: string; readonly moduleUrl: string }[];
  readonly appId?: string;
  readonly appRole?: "viewer" | "editor";
  readonly appMode?: string;
  readonly appExample?: string;
  readonly locks?: Partial<WgpuBootLocks>;
  readonly defaults?: Partial<WgpuBootDefaults>;
  readonly brand?: string;
  readonly hub?: WgpuBootHub;
  readonly hubPluginDiscovery?: WgpuHubDiscoveryScopeV1;
  readonly rendererModuleUrl?: string;
  /** 📂️ The product's Open file format catalog (React's `ShellHostPortsV1.formatCatalog`): claims, revision sniffs and package claims the Worker routes picked files by. */
  readonly formatCatalog?: PickedFileFormatCatalogPortV1;
};

/** 🎬️ Owns host resource loading and lifecycle capabilities for one renderer mount. */
export type FrameworkOsWgpuBootExecution = {
  readonly rendererWasmUrl?: string;
  readonly frameWorkerUrl?: string;
  readonly pageBindings?: boolean;
  readonly suppressAutoIntroduction?: boolean;
  readonly signal?: AbortSignal;
  readonly onProgress?: (event: WgpuBootProgress) => void;
};

const DEFAULT_RENDERER_MODULE_URL = "/renderer-modules/wgpu/semio-renderer-wgpu-component.js";

/** 🪆️ Boots one independently rooted frame Worker and retires only that mount. */
export async function bootFrameworkOsWgpu(options: FrameworkOsWgpuBootOptions, execution: FrameworkOsWgpuBootExecution = {}): Promise<WgpuBrowserMount> {
  const rootId = options.rootId ?? "root";
  const root = document.getElementById(rootId);
  if (!root) throw new Error("missing #" + rootId);
  const catalog: PluginCatalogRowsV1 = {
    ...options.catalog,
    targets: options.catalog.targets.map((row) => ({ ...row, moduleUrl: publishedModuleUrl(row.moduleUrl) })),
  };
  const { plugins, descriptor, pluginRegistrySelection } = resolveEmbeddedWgpuBoot({
    modules: options.plugins?.map(({ pluginId, moduleUrl }) => ({ pluginId, moduleUrl: publishedModuleUrl(moduleUrl) })) ?? catalog.targets, baseUrl: window.location.href, hash: window.location.hash,
    overrides: { plugin: options.plugin, appId: options.appId, appRole: options.appRole, appMode: options.appMode, appExample: options.appExample, brandId: options.brand, locks: options.locks, defaults: options.defaults, hub: options.hub },
  });
  const moduleUrl = new URL(publishedModuleUrl(options.rendererModuleUrl ?? DEFAULT_RENDERER_MODULE_URL), window.location.href).href;
  const wasmUrl = execution.rendererWasmUrl === undefined ? moduleUrl.replace(/\.js(?=[?#]|$)/u, "_bg.wasm") : publishedModuleUrl(execution.rendererWasmUrl);
  const frameWorkerUrl = execution.frameWorkerUrl === undefined ? undefined : publishedModuleUrl(execution.frameWorkerUrl);
  const locale = Locale.fromLanguageTag(descriptor.locks.locale || navigator.language).id as "en" | "de";
  return mountWgpuBrowserHost(root, { extensionStoreConfigured: options.extensionStoreConfigured ?? readWgpuExtensionStoreCapability(document), hubPluginDiscovery: options.hubPluginDiscovery, catalog, formatCatalog: options.formatCatalog, nativeCatalog: options.nativeCatalog ?? emptyNativeCatalogV1(), descriptor, locale, mountId: rootId, rendererModuleUrl: moduleUrl, rendererWasmUrl: wasmUrl, plugins, pluginRegistrySelection, frameWorkerUrl, pageBindings: execution.pageBindings, suppressAutoIntroduction: execution.suppressAutoIntroduction, signal: execution.signal, onProgress: execution.onProgress });
}

export type { WgpuBootProgress } from "../🌐️browser-host/🟦️.ts";
