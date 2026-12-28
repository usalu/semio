/** 🧩️ Admits the required published component descriptors against the receipt-pinned candidate server. */
import fixture from "./candidate-components.json" with { type: "json" };
import { fetchPackageDescriptor } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🛂️descriptor-admission/🟦️.ts";
import { componentPackageReceiptSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📥️receipt/🟦️.ts";
import { MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE, MODULE_BRIDGE_FILE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";

type Component = typeof fixture.components[number];
type Admission = (pluginId: string, url: string) => Promise<{ packageId: string; manifest: { pluginId: string } }>;

/** 🔗️ Names each owned module inside the selected versioned release. */
export function candidateModuleUrl(origin: URL, release: string, component: Component): string {
  const base = new URL("r/" + encodeURIComponent(release) + "/", origin);
  const route = component.role === "extension" ? MODULE_EXTENSION_ROUTE : MODULE_PLUGIN_ROUTE;
  return new URL(route.replace(/^\/+/, "") + "/" + encodeURIComponent(component.directory) + "/" + encodeURIComponent(MODULE_BRIDGE_FILE), base).href;
}

/** 🛂️ Proves presence and descriptor/receipt identity; does not claim exact boot membership. */
export async function admitCandidateComponents(origin: URL, release: string, files: ReadonlyMap<string, string>, admit: Admission = (id, url) => fetchPackageDescriptor(id, url, componentPackageReceiptSource)): Promise<readonly string[]> {
  const ids = new Set<string>();
  for (const component of fixture.components) {
    if (ids.has(component.pluginId)) throw new Error("duplicate required component: " + component.pluginId);
    ids.add(component.pluginId);
    const url = candidateModuleUrl(origin, release, component);
    const bridge = decodeURIComponent(new URL(url).pathname).slice(1);
    if (!files.has(bridge)) throw new Error("candidate component bridge missing: " + component.pluginId);
    const result = await admit(component.pluginId, url);
    if (result.manifest.pluginId !== component.pluginId || result.packageId !== component.packageId) throw new Error("candidate descriptor identity mismatch: " + component.pluginId);
  }
  return [...ids];
}
