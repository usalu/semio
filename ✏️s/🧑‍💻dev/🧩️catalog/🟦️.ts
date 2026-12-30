import { admitPluginCatalogV1, pluginCatalogV1 } from "@semio-tech/plugin-registry/catalog";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { EXTENSION_TARGETS, PLUGIN_BUILD_TARGETS, PLUGIN_HOST_CONFIGS, pluginModuleUrl, extensionModuleUrl } from "./🤖️generated/🧩️plugins/🟦️.ts";
import { PLAYGROUND_BUILD_TARGETS } from "./🤖️generated/🎮️playgrounds/🟦️.ts";
import { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE, moduleDirectoryName, parseModuleDirectories } from "@semio-tech/plugin-registry/deployment";
import type { GeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";

/** 🧩️ Specific application assembly owns and admits its generated installed inventory. */
export function composeSpecificOsCatalogV1(baseUrl: string, control: PluginCatalogAdmissionV1, session?: Readonly<{variant:string;plugins:readonly Readonly<{pluginId:string;moduleUrl:string;contributes?:readonly string[];consumes?:readonly string[];activationEvents?:readonly string[];dependencies?:readonly Readonly<{pluginId:string}>[]}>[]}>, projection?: GeneratedCatalogProjection) {
  const all = projection?.entries ?? [...PLUGIN_BUILD_TARGETS, ...EXTENSION_TARGETS], selected = session && new Set(session.plugins.map(row=>row.pluginId));
  const directories = projection && parseModuleDirectories({ version: 1, modules: projection.entries.map(({ pluginId, directoryName }) => ({ pluginId, directoryName })) });
  const moduleUrl = (row: typeof all[number]) => directories ? `${row.role === "extension" ? MODULE_EXTENSION_ROUTE : MODULE_PLUGIN_ROUTE}/${moduleDirectoryName(row.pluginId, directories)}/${MODULE_BRIDGE_FILE}` : row.role === "extension" ? extensionModuleUrl(row.pluginId) : pluginModuleUrl(row.pluginId);
  if(session){
    if(session.variant!=="s"||selected!.size!==session.plugins.length||!selected!.has("space"))throw Error("Exact prepared S session required");
    for(const item of session.plugins){const matches=all.filter(row=>row.pluginId===item.pluginId),row=matches[0];if(matches.length!==1||!row||row.dependsOn.some(id=>!selected!.has(id))||item.moduleUrl!==moduleUrl(row)||JSON.stringify(item.dependencies?.map(value=>value.pluginId)??[])!==JSON.stringify(row.dependsOn)||JSON.stringify(item.contributes??[])!==JSON.stringify(row.contributes)||JSON.stringify(item.consumes??[])!==JSON.stringify(row.consumes)||JSON.stringify(item.activationEvents??[])!==JSON.stringify(row.activationEvents))throw Error("Prepared S session differs from captured catalog");}
  }
  const targets=selected?all.filter(row=>selected.has(row.pluginId)):all,installed=new Set(targets.map(row=>row.pluginId));
  const rows = admitPluginCatalogV1({
    version: 1,
    targets: targets.map(row => ({ pluginId: row.pluginId, wasmOut: row.wasmOut, role: row.role, capabilities: row.capabilities, ...("tags" in row ? { tags: row.tags } : {}), ...(row.role === "extension" ? { extends: row.extends } : {}), contributes: row.contributes, consumes: row.consumes, dependsOn: row.dependsOn, activationEvents: row.activationEvents, moduleUrl: new URL(moduleUrl(row), baseUrl).href })),
    hosts: (projection ? projection.entries.flatMap(row => row.host ? [{ pluginId: row.pluginId, ...row.host }] : []) : PLUGIN_HOST_CONFIGS).filter(row=>installed.has(row.pluginId)).map(row => ({ pluginId: row.pluginId, landingAppId: row.landingAppId, hostAppId: row.hostAppId })),
    playgrounds: (projection?.playgrounds ?? PLAYGROUND_BUILD_TARGETS).filter(row => installed.has(row.pluginId)).map(row => ({ variant: row.variant, pluginId: row.pluginId, ...("guests" in row ? { guests: row.guests } : {}), aliases: row.aliases, ...(row.app === undefined ? {} : { app: row.app }) })),
  }, control);
  return { rows, catalog: pluginCatalogV1(rows) };
}
