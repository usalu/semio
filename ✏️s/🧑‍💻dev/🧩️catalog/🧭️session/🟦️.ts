import { admitPluginCatalogV1 } from "@semio-tech/plugin-registry/catalog";
import { MODULE_BRIDGE_FILE, MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE, moduleDirectoryName, parseModuleDirectories } from "@semio-tech/plugin-registry/deployment";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";

type Entry = Readonly<{ pluginId: string; directoryName: string; tags?: readonly string[]; wasmOut: string; role: "plugin" | "extension"; capabilities: readonly string[]; extends?: string; dependsOn: readonly string[]; contributes: readonly string[]; consumes: readonly string[]; activationEvents: readonly string[] }>;
type SessionEntry = Readonly<{ pluginId: string; moduleUrl: string; dependencies: readonly Readonly<{ pluginId: string }>[]; contributes: readonly string[]; consumes: readonly string[]; activationEvents: readonly string[] }>;
type Playground = Readonly<{ variant: string; pluginId: string; aliases: readonly string[]; app?: string }>;
type Session = Readonly<{ variant: string; registryPluginId: string; defaultAppId?: string; hostMode: boolean; host?: unknown; plugins: readonly SessionEntry[] }>;
const same = (left: unknown, right: unknown): boolean => JSON.stringify(left) === JSON.stringify(right);

/** 🧭️ Admits the exact published local site session and projects its selected catalog rows. */
export function preparedLocalSiteCatalogV1(entriesInput: unknown, playgroundsInput: unknown, sessionInput: unknown, identity: Readonly<{ variant: string; pluginId: string; app: string }>, baseUrl: string, control: PluginCatalogAdmissionV1) {
  const { variant, pluginId, app } = identity;
  if (!Array.isArray(entriesInput) || !Array.isArray(playgroundsInput) || !sessionInput || typeof sessionInput !== "object") throw Error("Prepared local site catalog required");
  const entries = entriesInput as Entry[], playgrounds = playgroundsInput as Playground[], session = sessionInput as Session;
  const rows = playgrounds.filter(row => row?.variant === variant);
  if (rows.length !== 1 || rows[0]!.pluginId !== pluginId || rows[0]!.app !== app || session.variant !== variant || session.registryPluginId !== pluginId || session.defaultAppId !== rows[0]!.app || session.hostMode !== false || session.host !== undefined || !Array.isArray(session.plugins)) throw Error("Exact local site app session required");
  const byId = new Map(entries.map(row => [row?.pluginId, row]));
  const held = new Set(session.plugins.map(row => row?.pluginId));
  if (byId.size !== entries.length || held.size !== session.plugins.length || held.size !== entries.length || !held.has(pluginId)) throw Error("Exact local site session owners required");
  const directories = parseModuleDirectories({ version: 1, modules: entries.map(row => ({ pluginId: row.pluginId, directoryName: row.directoryName })) });
  const targets = session.plugins.map(item => {
    const row = byId.get(item.pluginId);
    if (!row || !Array.isArray(item.dependencies) || !Array.isArray(row.dependsOn) || !row.dependsOn.every(id => held.has(id)) || !same(item.dependencies, row.dependsOn.map(pluginId => ({ pluginId }))) || !same(item.contributes, row.contributes) || !same(item.consumes, row.consumes) || !same(item.activationEvents, row.activationEvents)) throw Error("local site session differs from its catalog");
    const route = row.role === "extension" ? MODULE_EXTENSION_ROUTE : MODULE_PLUGIN_ROUTE;
    const expected = `${route}/${moduleDirectoryName(row.pluginId, directories)}/${MODULE_BRIDGE_FILE}`;
    if (item.moduleUrl !== expected) throw Error("local site session module route mismatch");
    return { pluginId: row.pluginId, wasmOut: row.wasmOut, role: row.role, capabilities: row.capabilities, ...(row.tags === undefined ? {} : { tags: row.tags }), ...(row.extends === undefined ? {} : { extends: row.extends }), contributes: row.contributes, consumes: row.consumes, dependsOn: row.dependsOn, activationEvents: row.activationEvents, moduleUrl: new URL(expected, baseUrl).href };
  });
  return admitPluginCatalogV1({ version: 1, targets, hosts: [], playgrounds: [{ variant, pluginId, aliases: rows[0]!.aliases, app: rows[0]!.app }] }, control);
}
