import { readWgpuExtensionStoreCapability } from "../🌐️browser-host/store-capability.ts";
import {emptyNativeCatalogV1,readNativeCatalogV1} from "@semio-tech/plugin-registry/runtime";
import { admitPluginCatalogV1 } from "../../../../../🔌️plugin/📇️registry/🟦️.ts";
import { documentBootMetaReader, resolveWgpuBootDescriptor, stripBootBrokerProof, wgpuReadinessBeacon, WGPU_READINESS_BEACON_UNKNOWN_PLUGIN } from "../🧭️boot-descriptor/🟦️.ts";
import { mountWgpuBrowserHost } from "../🌐️browser-host/🟦️.ts";
import { Locale } from "@semio-tech/ui-locale-rs/index";
import {readIssuedWgpuHubOriginV1,readIssuedWgpuScopeV1} from "./🎫️issued-scope/🟦️.ts";

export { WGPU_CANVAS_ID, WGPU_INTROSPECTION_GLOBAL, WGPU_HUB_PROJECTION_GLOBAL, WGPU_ACCESSIBILITY_MIRROR_ID } from "../🌐️browser-host/🟦️.ts";

await new Promise<void>(resolve => {
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", () => resolve(), { once: true });
  else resolve();
});
const root = document.getElementById("root");
if (!root) throw new Error("missing-root: #root is unavailable");
try {
  const inventory = document.getElementById("semio-plugin-catalog");
  const text = inventory?.textContent;
  if (!text || text.length > 2097152) throw new Error("plugin-catalog-invalid: missing or oversized supplied inventory");
  const catalog = admitPluginCatalogV1(JSON.parse(text), { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {} });
  const resolved = resolveWgpuBootDescriptor({ search: window.location.search, hash: window.location.hash, meta: documentBootMetaReader(document), defaultVariant: "" });
  stripBootBrokerProof(window.location, window.history);
  const issuedHubOrigin = readIssuedWgpuHubOriginV1(document, window.location);
  const readHubPluginDiscoveryScope = issuedHubOrigin ? async (signal: AbortSignal) => {
    const next = await readIssuedWgpuScopeV1(AbortSignal.any([signal, AbortSignal.timeout(1500)]));
    if (!next || next.hubOrigin !== issuedHubOrigin) throw new Error("issued WGPU scope unavailable");
    return next;
  } : undefined;
  const descriptor = issuedHubOrigin ? {...resolved, hub: {hubUrl: issuedHubOrigin, user: resolved.hub?.user ?? "", dataDir: resolved.hub?.dataDir ?? ""}} : resolved;
  const locale = Locale.fromLanguageTag(descriptor.locks.locale || navigator.language).id as "en" | "de";
  const nativeText=document.getElementById("semio-native-catalog")?.textContent;
  const nativeCatalog=readNativeCatalogV1(nativeText?JSON.parse(nativeText):emptyNativeCatalogV1());
  await mountWgpuBrowserHost(root, { extensionStoreConfigured: readWgpuExtensionStoreCapability(document), catalog, nativeCatalog, descriptor, ...(readHubPluginDiscoveryScope ? { readHubPluginDiscoveryScope } : {}), pluginRegistrySelection: descriptor.pluginVariant ? "variant" : "all", locale, mountId: "root", pageBindings: true });
} catch (error) {
  const detail = error instanceof Error ? error.message : String(error);
  wgpuReadinessBeacon(document.documentElement, WGPU_READINESS_BEACON_UNKNOWN_PLUGIN).error();
  if (!root.querySelector('[role="alert"]')) {
    const banner = document.createElement("div");
    banner.setAttribute("role", "alert");
    banner.textContent = detail;
    root.append(banner);
    console.error("wgpu renderer fault: worker-boot-failed: " + detail);
  }
  throw error;
}
