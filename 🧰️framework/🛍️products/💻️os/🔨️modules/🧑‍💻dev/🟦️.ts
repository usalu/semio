// #region 🧲️Header
/** 🖥️ OS dev runner — boots the Rust program framework with a selectable renderer. */
// #endregion 🧲️Header

import "./🎨️.css";


import type { AppRole } from "@semio-tech/framework";
import { resolvePlaygroundBoot } from "@semio-tech/framework";
import { admitPluginCatalogV1, pluginCatalogV1 } from "../🔌️plugin/📇️registry/🟦️.ts";
import type { PluginCatalogRowsV1, PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { resolveShellBrandById } from "./🏷️brand/🟦️.ts";
import { resolveBootQueryAppRole, resolveBootQueryExampleId } from "./🔗️boot-query/🟦️.ts";
import { readEmbeddedSiteV1, selectPlaygroundVariantV1, siteExampleV1, siteNavigationV1 } from "./🌐️site/🟦️.ts";

/** 🚀️ Boots the selected playground with its owner's browser contributions. */
export async function bootFrameworkOsDev(options: { readonly catalogRows: PluginCatalogRowsV1; readonly variant: string; readonly admission: PluginCatalogAdmissionV1; readonly backboneWorkerFactory?: import("@semio-tech/framework-renderer-react").FrameworkOsBootExecution["backboneWorkerFactory"]; readonly documentServices?: import("@semio-tech/framework-renderer-react").FrameworkOsBootExecution["documentServices"]; readonly brands: readonly import("@semio-tech/framework").ShellBrand[]; readonly formatCatalog?: import("@semio-tech/framework-renderer-react").ShellHostPortsV1["formatCatalog"]; readonly samples?: import("@semio-tech/framework-renderer-react").ShellHostPortsV1["samples"]; readonly surfaceSessionFactories?: import("@semio-tech/framework-renderer-react").FrameworkOsBootOptions["surfaceSessionFactories"] }) {
const renderer = import.meta.env.VITE_SEMIO_RENDERER ?? import.meta.env.SEMIO_RENDERER ?? "react";
const rows = admitPluginCatalogV1(options.catalogRows, options.admission), catalog = pluginCatalogV1(rows);
const site = typeof document === "undefined" ? undefined : readEmbeddedSiteV1(document);
const variant = selectPlaygroundVariantV1({ built: options.variant, playgrounds: catalog.playgrounds, search: typeof window === "undefined" ? "" : window.location.search, site });
const boot = resolvePlaygroundBoot(catalog, variant);
if (variant && boot.plugins.length === 0) throw new Error(`plugin-catalog-invalid: selected variant ${variant} is absent`);
const pluginFilter = boot.variant;
/** 📌️ Pinned app: the serve passes `VITE_SEMIO_APP_ID` as `""` when the playground row declares no
 * `app`, and ShellHost treats any defined `appId` as a pin it must find in the primary manifest — so an
 * empty value must fall through to the playground default, never reach the shell as a pin. */
const appId = (variant === options.variant && import.meta.env.VITE_SEMIO_APP_ID) || boot.defaultAppId;

/** 👁️✏️ Per-server default surface role (contract §5): `VITE_SEMIO_APP_ROLE` is
 * `"viewer"`|`"editor"`, UNSTATED by default so the pinned app id names the role. Mirrors
 * `resolveBootAppRole`'s own validation so an unrecognized value is ignored rather than throwing. */
const envAppRole: AppRole | undefined = import.meta.env.VITE_SEMIO_APP_ROLE === "viewer" ? "viewer" : import.meta.env.VITE_SEMIO_APP_ROLE === "editor" ? "editor" : undefined;

/** 👁️✏️ Per-navigation surface role: `?role=viewer`/`?role=editor` wins over the env default, so
 * `http://127.0.0.1:6018/?plugin=<variant>&role=viewer` opens the viewer without restarting the server —
 * the React half of the `?role=` axis the wgpu browser boot already reads. */
const appRole: AppRole | undefined = typeof window === "undefined" ? envAppRole : resolveBootQueryAppRole(window.location.search, envAppRole);

/** 🏷️ Baked-in shell brand for this artifact (registry `brand` column or `SEMIO_BRAND`); no `?query=` override. */
const brand = resolveShellBrandById(options.brands, import.meta.env.VITE_SEMIO_BRAND || undefined);

/** 🔒️ Boot-time-only shell preference locks; unlike `program`, these have no `?query=` override. */
const locks = {
  exampleId: import.meta.env.VITE_SEMIO_LOCKED_EXAMPLE || undefined,
  locale: import.meta.env.VITE_SEMIO_LOCKED_LOCALE || undefined,
  terminology: import.meta.env.VITE_SEMIO_LOCKED_TERMINOLOGY || undefined,
  themeId: import.meta.env.VITE_SEMIO_LOCKED_THEME || undefined,
  appearance: import.meta.env.VITE_SEMIO_LOCKED_APPEARANCE || undefined,
};

/** 🎛️ Boot-time shell preference defaults — seed values that keep their in-app switcher visible.
 * `?example=` is the per-navigation axis over the `VITE_SEMIO_DEFAULT_EXAMPLE` per-server seed, the
 * React half of the axis the wgpu browser boot reads into its own `active_example_id`, so one url opens
 * the same document on 6018 and 6118. A static site's editor page seeds the example its declaration names.
 * It seeds a DEFAULT, never a lock: the picker stays live. */
const defaults = {
  exampleId: typeof window === "undefined" ? import.meta.env.VITE_SEMIO_DEFAULT_EXAMPLE || undefined : resolveBootQueryExampleId(window.location.search, siteExampleV1(site) || import.meta.env.VITE_SEMIO_DEFAULT_EXAMPLE || undefined),
};

if (typeof document !== "undefined" && document.getElementById("root") != null ) {
  const plugins = boot.plugins;
  if (renderer !== "wgpu") {
    const [{ bootFrameworkOs }, { createFrameworkOsHostPortsV1 }] = await Promise.all([
      import("@semio-tech/framework-renderer-react"),
      import("./🪝️host-ports/🟦️.ts"),
    ]);
    return bootFrameworkOs({ catalog: rows, plugin: pluginFilter, plugins, surfaceSessionFactories: options.surfaceSessionFactories, appId, appRole, locks, defaults, brand, siteNavigation: site && siteNavigationV1(site) }, { backboneWorkerFactory: options.backboneWorkerFactory, documentServices: options.documentServices, hostPorts: createFrameworkOsHostPortsV1({ ...(options.formatCatalog === undefined ? {} : { formatCatalog: options.formatCatalog }), ...(options.samples === undefined ? {} : { samples: options.samples }) }) }).catch((error) => {
      console.error("[TRACE] os-dev react boot failed", error);
      throw error;
    });
  }
  const { bootFrameworkOsWgpu } = await import("@semio-tech/framework-renderer-wgpu");
  const mounted = await bootFrameworkOsWgpu({ catalog: rows, plugin: pluginFilter || undefined, appId, appRole, locks, defaults, brand: brand?.id, formatCatalog: options.formatCatalog }, { frameWorkerUrl: "/🎞️frame-worker.js/🟨️.js", pageBindings: true });
  return { dispose: () => { void mounted(); } };
}
return { dispose() {} };

}
