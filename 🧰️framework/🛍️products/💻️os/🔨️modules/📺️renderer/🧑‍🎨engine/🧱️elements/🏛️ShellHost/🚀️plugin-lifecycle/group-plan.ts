import { requiredDependencies, resolvePluginLoadOrder, type PluginRegistryEntry } from "@semio-tech/framework";

/** 🧭️ Plans dependency-first installation or replacement of a selected group. */
export function planPluginGroupLoad(entries: readonly PluginRegistryEntry[], selected: readonly string[], active: ReadonlySet<string>, reloadSelected = false): string[] {
  const byId = new Map(entries.map(entry => [entry.pluginId, entry]));
  const closure = new Map<string, PluginRegistryEntry>();
  const visit = (id: string): void => {
    if (closure.has(id)) return;
    const entry = byId.get(id);
    if (!entry) throw new Error(`plugin dependency ${id} is unavailable`);
    const dependencies = requiredDependencies(entry);
    closure.set(id, { ...entry, dependencies });
    for (const dependency of dependencies) visit(dependency.pluginId);
  };
  for (const id of selected) visit(id);
  const { order, errors } = resolvePluginLoadOrder([...closure.values()]);
  if (errors.length) throw new Error(`plugin dependency graph: ${JSON.stringify(errors)}`);
  const selectedIds = new Set(selected);
  return order.filter(id => !active.has(id) || (reloadSelected && selectedIds.has(id)));
}

/** 🪝️ Orders retirement using resident edges that survive the requested selection. */
export function planPluginGroupUnload(entries: readonly PluginRegistryEntry[], selected: readonly string[], active: ReadonlySet<string>, protectedIds: ReadonlySet<string>): { unload: string[]; blocked: string[] } {
  const selectedIds = new Set(selected);
  const removable = new Set([...selectedIds].filter(id => active.has(id) && !protectedIds.has(id)));
  let changed = true;
  while (changed) {
    changed = false;
    for (const entry of entries) if (active.has(entry.pluginId) && !removable.has(entry.pluginId)) {
      for (const dependency of requiredDependencies(entry)) if (removable.delete(dependency.pluginId)) changed = true;
    }
  }
  const byId = new Map(entries.map(entry => [entry.pluginId, entry]));
  const targets = [...removable].map(id => {
    const entry = byId.get(id);
    if (!entry) throw new Error(`resident plugin ${id} is unavailable`);
    const dependencies = requiredDependencies(entry).filter(dependency => removable.has(dependency.pluginId)).map(({ pluginId }) => ({ pluginId }));
    return { pluginId: id, dependencies };
  });
  const { order, errors } = resolvePluginLoadOrder(targets);
  if (errors.length) throw new Error(`resident plugin dependency graph: ${JSON.stringify(errors)}`);
  return {
    unload: [...order].reverse(),
    blocked: [...selectedIds].filter(id => active.has(id) && !removable.has(id)).sort(),
  };
}
