import { publishedModuleUrl } from "@semio-tech/assets/published-page";
import { PLUGIN_LOAD_CEILING_MS } from "../🔌️PluginRuntime/🫀️load-progress/🟦️.ts";
import { announceBootProgressModulesV1 } from "../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import type { PluginCatalogRowsV1 } from "@semio-tech/framework/plugin-catalog";
import { prepareDescriptorCatalogV1, resolveFrameworkOsCatalogConfigurationV1 } from "./🧩️catalog/🟦️.ts";

// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🐚️Shell/component.tsx
/** 🐚️ `🐚️Shell` — the pre-mount boot entry point `bootFrameworkOs` and its option and execution types.
 * The rest of the former core shell module lives in the child folders beside this file: boot locks and
 * defaults (`🔒️boot-and-locks`), program sessions, peer interaction, the `ShellState` slice shapes, the
 * closed `ShellAction` union, the slice reducers and root store (`🕹️shell-store`, the `useReducer` store
 * that replaced ~38 independent `useState` calls). The scoped React error boundary lives in `🧯️fault-boundary`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { createRoot } from "../⚛️react-port/🟦️.ts";
import { bootstrapElementsSurfaceChromeDocument } from "@semio-tech/ui-react";
import { createBrowserStoragePort, createMemoryStoragePort, type AppRole, type ShellBrand } from "@semio-tech/framework";
import { FrameworkOsShell } from "../🏛️ShellHost/🟦️.tsx";
import { installStorageFallbackV1 } from "./🧯️blocked-storage/🟦️.ts";
import { ShellSiteContext, shellSiteNavigationItem, type ShellSiteNavigationV1 } from "../🧭️SiteNavigation/🟦️.tsx";
import { readUiPreferences } from "../🎚️UiPreferences/🟦️.ts";
import { clearDurableShellStorage, type FrameworkOsDefaults, type FrameworkOsLocks, isEphemeralShellBrand, mergeShellLockSources, resolveBootAppRole, resolveShellDefaults, resolveShellLocks } from "./🔒️boot-and-locks/🟦️.ts";
import { ShellProductContext, WHOLE_SHELL_PRODUCT_V1 } from "../🏛️ShellHost/🛍️product/🟦️.ts";
import { WorldProjectionOfferContext } from "@semio-tech/framework/infinite/world/r3f";

// #endregion 🔌️Adapters
//#region 🔖️types

/** 🎬️ Owns host service and worker construction capabilities for one React mount. */
export type FrameworkOsBootExecution = {
  readonly backboneWorkerFactory?: () => Worker;
  readonly documentServices?: readonly import("@semio-tech/framework/inference/service").InstalledServicePresentationV1<import("../⚛️react-port/🟦️.ts").ReactNode>[];
  readonly hostPorts?: import("../🏛️ShellHost/🪝️host-ports/🟦️.ts").ShellHostPortsV1;
};

export type FrameworkOsBootOptions = {
  readonly catalog: PluginCatalogRowsV1;
  readonly surfaceSessionFactories?: readonly import("@semio-tech/framework/canvas/react-renderer").AppSurfaceSessionFactory[];
  readonly rootId?: string;
  readonly plugin?: string;
  readonly plugins?: readonly { readonly pluginId: string; readonly moduleUrl: string }[];
  readonly appId?: string;
  /** 👁️✏️ Boot-time surface role preference (contract freeze §5) — resolved by
   * {@link resolveBootAppRole}; unstated when omitted, so the pinned `appId` names the role. */
  readonly appRole?: AppRole;
  readonly locks?: FrameworkOsLocks;
  readonly defaults?: FrameworkOsDefaults;
  readonly brand?: ShellBrand;
  /** 🧭️ The pages of the static site this shell is one of; the navbar then leads back and across. */
  readonly siteNavigation?: ShellSiteNavigationV1;
};

//#endregion 🔖️types
//#region Boot
export async function bootFrameworkOs(options: FrameworkOsBootOptions, execution: FrameworkOsBootExecution = {}): Promise<{ dispose(): void }> {
  const composition = resolveFrameworkOsCatalogConfigurationV1(execution.hostPorts?.catalogAdmission, options.catalog, options.plugin || undefined, { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {} }, options.plugins === undefined);
  const root = document.getElementById(options.rootId ?? "root");
  if (!root) throw new Error("missing #root");
  const preparation = options.plugins !== undefined ? Promise.resolve({ catalog: composition.catalog, boot: composition.boot }) : prepareDescriptorCatalogV1(composition.catalog, options.plugin ?? "", undefined, AbortSignal.timeout(PLUGIN_LOAD_CEILING_MS));
  installStorageFallbackV1();
  const locks = resolveShellLocks(mergeShellLockSources(options.brand?.locks, options.locks));
  const defaults = resolveShellDefaults(options.brand, options.defaults);
  const ephemeral = isEphemeralShellBrand(options.brand);
  if (ephemeral) clearDurableShellStorage();
  if (options.brand) document.title = options.brand.windowTitle;
  const storage = ephemeral ? createMemoryStoragePort() : createBrowserStoragePort();
  bootstrapElementsSurfaceChromeDocument(locks.appearance ?? readUiPreferences(storage).appearance ?? "system");
  const appRole = resolveBootAppRole(options.appRole);
  const prepared = await preparation;
  const plugins = options.plugins?.map(({ pluginId, moduleUrl }) => ({ pluginId, moduleUrl: publishedModuleUrl(moduleUrl) })) ?? prepared.boot.plugins;
  announceBootProgressModulesV1(plugins.map(entry => entry.moduleUrl));
  const mounted = createRoot(root);
  const product = execution.hostPorts?.product ?? WHOLE_SHELL_PRODUCT_V1;
  mounted.render(
    <ShellProductContext.Provider value={product}>
      <WorldProjectionOfferContext.Provider value={product.projections}>
        <ShellSiteContext.Provider value={options.siteNavigation}><FrameworkOsShell navbarTrailingItems={options.siteNavigation && [shellSiteNavigationItem(options.siteNavigation)]} catalog={prepared.catalog} backboneWorkerFactory={execution.backboneWorkerFactory} documentServices={execution.documentServices} hostPorts={execution.hostPorts} pluginFilter={options.plugin} plugins={plugins} surfaceSessionFactories={options.surfaceSessionFactories} appId={options.appId} appRole={appRole} locks={locks} defaults={defaults} brand={options.brand} ownsPage /></ShellSiteContext.Provider>
      </WorldProjectionOfferContext.Provider>
    </ShellProductContext.Provider>,
  );
  return { dispose: () => mounted.unmount() };
}
//#endregion Boot
