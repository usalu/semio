/** 🧩️ One plugin row of the generated registry (`🔌️plugins.json`) as far as a component model closure reads it. */
export interface McpRegistryRowV1 { readonly pluginId: string; readonly cratePath: string; readonly consumes: readonly string[]; readonly contributes: readonly string[]; readonly dependsOn: readonly string[]; readonly extends?: string | null }

/** 🕸️ The plugins whose component models must exist beside `pluginId`'s own so a headless guest can evaluate: every contributor of a capability the plugin consumes (for example every `flow.extension`) that extends the plugin or one of its transitive dependencies. Contributors that extend an unrelated host stay out. The plugin itself comes first, contributors follow in registry order, each once. */
export function mcpComponentModelClosureV1(rows: readonly McpRegistryRowV1[], pluginId: string): readonly McpRegistryRowV1[] {
  const byId = new Map(rows.map(row => [row.pluginId, row]));
  const root = byId.get(pluginId);
  if (!root) return [];
  const hosts = new Set<string>(), pending = [pluginId];
  for (let id = pending.pop(); id !== undefined; id = pending.pop()) {
    if (hosts.has(id)) continue;
    hosts.add(id);
    for (const dependency of byId.get(id)?.dependsOn ?? []) pending.push(dependency);
  }
  const consumed = new Set<string>();
  for (const id of hosts) for (const capability of byId.get(id)?.consumes ?? []) consumed.add(capability);
  return [root, ...rows.filter(row => row.pluginId !== pluginId && row.extends != null && hosts.has(row.extends) && row.contributes.some(capability => consumed.has(capability)))];
}
