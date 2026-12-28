import {RUNTIME_ASSET_CHANNELS} from "@semio-tech/framework-canvas-ts/runtime-assets";
import {frameworkOsViteArtifactPathsV1} from "@semio-tech/framework-os-dev/builder/vite/artifacts";
import { repositoryCachePartitionRootDataV1 } from "@semio-tech/repo-lib/storage";
import {emptyNativeCatalogV1,readNativeCatalogV1,type NativeCatalogV1} from "@semio-tech/plugin-registry/runtime";
import type { PluginCatalogRowsV1 } from "@semio-tech/framework/plugin-catalog";
import { createAssetBuildPluginsV1, type AssetDeliveryModeV1, type AssetDeliveryDeclarationV1 } from "@semio-tech/assets/resolver/dispatch";
import { PLAYGROUND_ASSET_PROVIDERS_V1 } from "@semio-tech/plugin-registry/playground/assets/composition";
import { MODULE_ROUTES, MODULE_VENDOR_DIRECTORY } from "@semio-tech/plugin-registry/deployment";
import { PREVIEW2_VENDOR_RELATIVE } from "@semio-tech/framework-plugin/browser-bundle/imports";
import { packageAssetMounts } from "@semio-tech/framework-kernel";
import { FONT_ASSET } from "@semio-tech/framework-canvas-ts/fonts";
import { repoCacheDirectory } from "@semio-tech/process/execution";
import { existsSync, readFileSync, watch, type FSWatcher } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { semioEmojiIndexHtmlVitePlugin } from "@semio-tech/ui-styling/builder/vite/site-html";
import { playgroundIframeEmbedHeadersPlugin } from "@semio-tech/ui-styling/iframe";
import { staticDirVitePlugin } from "@semio-tech/ui-styling/builder/vite";
import type { OwnedBuildConfig, OwnedBuildPlugin } from "@semio-tech/ui-react/build-tooling";
import { semioAgentBridgeRendezvousVitePlugin } from "@semio-tech/framework-os-dev/vite-plugins/agent-bridge-rendezvous";
import { devStreamMuxServer } from "@semio-tech/framework-os-dev/vite-plugins/stream-mux-server";
import { semioExtensionStoreVitePlugin } from "@semio-tech/plugin-extension-store";
import { isWgpuPluginStoreWorkerRequestV1, WGPU_PLUGIN_STORE_WORKER_V1 } from "../👷️plugin-store-worker/🌐️scope/🟦️.ts";

/** 🗂️ The page URL the completed boot's unbundled `new Worker(new URL(…, import.meta.url))` of the local catalog resolves to, and the workspace file serving it. */
export const WGPU_STORE_WORKER_ROUTE = "/🏪️store/👷️worker/🟦️.ts";
export const WGPU_STORE_WORKER_SOURCE = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts";

export type WgpuBrowserConfiguration = {
  readonly catalog: PluginCatalogRowsV1;
  readonly nativeCatalog?: NativeCatalogV1;
  readonly workspace: string;
  readonly root: string;
  readonly profile: "prototype" | "release";
  readonly variant?: string;
  readonly compilerRoot: string;
  readonly moduleRoot: string;
  readonly capturedFontsRoot?: string;
  readonly openCapturedFile?: (path: string) => number | undefined;
  readonly extensionRoot: string;
  readonly bootRoot: string;
  readonly libraryRoot: string;
  readonly workerRoot: string;
  readonly pluginStoreWorkerRoot: string;
  readonly reloadFile: string;
  readonly assets: readonly AssetDeliveryDeclarationV1[];
  readonly assetServeMode: AssetDeliveryModeV1;
};

/** ♻️ Reloads browsers only after build activation publishes its completion marker. */
function completedArtifactReload(path: string): OwnedBuildPlugin {
  let watcher: FSWatcher | undefined;
  return {
    name: "wgpu-completed-artifact-reload",
    configureServer(server) {
      let previous = readFileSync(path, "utf8");
      watcher = watch(dirname(path), (_event, file) => {
        if (file !== null && file.toString() !== basename(path)) return;
        try {
          const next = readFileSync(path, "utf8");
          if (next === previous) return;
          previous = next;
          server.ws.send({ type: "full-reload", path: "*" });
        } catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOENT") console.error("WGPU activation observation failed", error); }
      });
      watcher.on("error", error => console.error("WGPU activation observation failed", error));
    },
    closeBundle() { watcher?.close(); watcher = undefined; },
  };
}

/** 🚏️ Projects each completed source to its one browser route. */
export function wgpuBrowserMounts(options: WgpuBrowserConfiguration): readonly (readonly [string, string])[] {
  const fontsRoot = options.capturedFontsRoot ?? frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(options.workspace, "products"), options.profile).fonts;
  return [
    ["/renderer-modules/wgpu", options.compilerRoot],
    [MODULE_ROUTES.plugin + "/" + PREVIEW2_VENDOR_RELATIVE, join(options.moduleRoot, PREVIEW2_VENDOR_RELATIVE)],
    [MODULE_ROUTES.plugin+"/"+MODULE_VENDOR_DIRECTORY, fontsRoot],
    ...RUNTIME_ASSET_CHANNELS.map(({route,directory})=>[route,resolve(options.workspace,directory)] as const),
    ...packageAssetMounts().map(([route, directory]) => [route, resolve(options.workspace, directory)] as const),
    ["/🚀️boot.js", options.bootRoot],
    ["/🎬️renderer-boot.js", options.libraryRoot],
    ["/🎞️frame-worker.js", options.workerRoot],
    [WGPU_PLUGIN_STORE_WORKER_V1.mountRoute, options.pluginStoreWorkerRoot],
    [MODULE_ROUTES.plugin, options.moduleRoot],
    [MODULE_ROUTES.extension, options.extensionRoot],
  ];
}

/** 🧊️ Mounts completed compiler/generator outputs and live modules without compiling or copying them. */
/** 🧭️ The per-SERVER boot axes this serve bakes into the page, the wgpu twin of React's
 * `VITE_SEMIO_*` build-time env (`🧑‍💻dev/🟦️.ts`): the `?query=` is the per-navigation axis, a
 * `<meta name="semio-*">` is the per-server default. Names and precedence are owned by
 * `../🧭️boot-descriptor/🟦️.ts`'s `WGPU_BOOT_META_NAMES`, restated here because a Vite config cannot
 * import the browser bundle. An unset variable injects no tag at all, so the page never carries an
 * empty pin. */
function bootAxisMetaTags(variant: string | undefined): { tag: string; attrs: Record<string, string>; injectTo: "head" }[] {
  const axes: [string, string | undefined][] = [
    ["semio-plugin", variant],
    ["semio-app-id", process.env.SEMIO_APP_ID],
    ["semio-app-role", process.env.SEMIO_APP_ROLE],
    ["semio-brand", process.env.SEMIO_BRAND],
    ["semio-brand-window-title", process.env.SEMIO_BRAND_WINDOW_TITLE],
    ["semio-brand-ephemeral", process.env.SEMIO_BRAND_EPHEMERAL],
    ["semio-brand-replay-introduction", process.env.SEMIO_BRAND_REPLAY_INTRODUCTION],
    ["semio-default-example", process.env.SEMIO_DEFAULT_EXAMPLE],
    ["semio-locked-example", process.env.SEMIO_LOCKED_EXAMPLE],
    ["semio-locked-locale", process.env.SEMIO_LOCKED_LOCALE],
    ["semio-locked-terminology", process.env.SEMIO_LOCKED_TERMINOLOGY],
    ["semio-locked-theme", process.env.SEMIO_LOCKED_THEME],
    ["semio-locked-appearance", process.env.SEMIO_LOCKED_APPEARANCE],
    ["semio-runtime-diagnostics", process.env.VITE_SEMIO_RUNTIME_DIAGNOSTICS ?? process.env.SEMIO_RUNTIME_DIAGNOSTICS],
  ];
  return axes.filter((entry): entry is [string, string] => Boolean(entry[1])).map(([name, content]) => ({ tag: "meta", attrs: { name, content }, injectTo: "head" }));
}

/** 🩺️ Projects server-owned boot axes into the actual WGPU page. */
export function wgpuBrowserSelectionPlugin(variant: string | undefined): OwnedBuildPlugin {
  return { name: "wgpu-browser-selection", transformIndexHtml: () => bootAxisMetaTags(variant) };
}

export function createWgpuBrowserConfig(options: WgpuBrowserConfiguration): OwnedBuildConfig {
  if (!["prototype", "release"].includes(options.profile)) throw new Error("Select a WGPU browser profile");
  for (const [root, file] of [[options.compilerRoot, "semio-renderer-wgpu-component.js"], [options.compilerRoot, "semio-renderer-wgpu-component_bg.wasm"], [options.bootRoot, "🟨️.js"], [options.libraryRoot, "🟨️.js"], [options.workerRoot, "🟨️.js"], [options.pluginStoreWorkerRoot, "🟨️.js"], [options.capturedFontsRoot ?? frameworkOsViteArtifactPathsV1(repositoryCachePartitionRootDataV1(options.workspace, "products"), options.profile).fonts, FONT_ASSET]] as const) if (!existsSync(join(root, file))) throw new Error("Missing prepared WGPU artifact: " + join(root, file));
  const mounts = wgpuBrowserMounts(options);
  const guarded = (root: string) => options.openCapturedFile !== undefined && (root === options.compilerRoot || root === options.capturedFontsRoot);
  return {
    root: options.root,
    publicDir: false,
    cacheDir: repoCacheDirectory(options.workspace, "vite", "wgpu", options.variant ?? "fixture", options.profile),
    optimizeDeps: { noDiscovery: true, include: [] },
    resolve: { alias: [{ find: WGPU_STORE_WORKER_ROUTE, replacement: join(options.workspace, WGPU_STORE_WORKER_SOURCE) }, ...mounts.map(([find, replacement]) => ({ find, replacement }))] },
    server: { watch: null, fs: { allow: [options.root, options.workspace, ...mounts.map(([, root]) => root).filter(root => !guarded(root))] }, ...(process.env.SEMIO_VITE_HMR === "0" ? { hmr: false } : {}) },
    plugins: [
      { ...playgroundIframeEmbedHeadersPlugin(), enforce: "pre" },
      { name: "wgpu-plugin-store-worker-scope", enforce: "pre", configureServer(server) {
        server.middlewares.use((request, response, next) => {
          if (isWgpuPluginStoreWorkerRequestV1(request.method, request.url, request.headers["service-worker"])) response.setHeader("Service-Worker-Allowed", "/");
          next();
        });
      } },
      semioEmojiIndexHtmlVitePlugin(options.root),
      { name: "extension-store-deployment-capability", transformIndexHtml: (_html: string, context: { server?: unknown }) => [{ tag: "meta", attrs: { name: "semio-extension-store", content: context.server ? "configured" : "static" }, injectTo: "head" as const }] },
      semioAgentBridgeRendezvousVitePlugin({ shellKind: "wgpu-web" }),
      semioExtensionStoreVitePlugin({ installRoot: options.extensionRoot, repoRoot: options.workspace, streams: devStreamMuxServer }) as OwnedBuildPlugin,
      ...mounts.flatMap(([route, root]) => staticDirVitePlugin(options.workspace, { kind: "static-dir", route, root }, guarded(root) ? options.openCapturedFile : undefined).filter(plugin => plugin.apply !== "build")),
      ...createAssetBuildPluginsV1(options.workspace, options.assets, PLAYGROUND_ASSET_PROVIDERS_V1, options.assetServeMode),
      {
        name: "wgpu-artifact-route-boundary",
        enforce: "pre",
        configureServer(server) {
          server.middlewares.use((request, response, next) => {
            let path: string;
            try { path = decodeURIComponent((request.url ?? "").split("?")[0] ?? ""); }
            catch { response.statusCode = 400; response.end(); return; }
            if (!mounts.some(([route]) => path === route || path.startsWith(route + "/"))) return next();
            response.statusCode = 404;
            response.end();
          });
        },
      },
      completedArtifactReload(options.reloadFile),
      wgpuBrowserSelectionPlugin(options.variant),
      { name: "wgpu-supplied-catalog", transformIndexHtml: () => [{ tag: "script", attrs: { id: "semio-plugin-catalog", type: "application/json" }, children: JSON.stringify(options.catalog).replaceAll("<", "\\u003c"), injectTo: "head" },{tag:"script",attrs:{id:"semio-native-catalog",type:"application/json"},children:JSON.stringify(readNativeCatalogV1(options.nativeCatalog??emptyNativeCatalogV1())).replaceAll("<","\\u003c"),injectTo:"head"}] },
      { name: "wgpu-serve-only", config(_config, environment) { if (environment.command !== "serve") throw new Error("Build the finite WGPU wasm target through the build tool"); } },
    ],
  };
}
