import { requiredDependencies, resolvePluginLoadOrder, versionSatisfies, type PluginRegistryEntry } from "@semio-tech/framework";

/** 🧭️ Plans dependency-first installation or replacement of a selected group. */
export function planPluginGroupLoad(entries: readonly PluginRegistryEntry[], selected: readonly string[], active: ReadonlySet<string>, reloadSelected = false, suppressed?: Pick<ReadonlySet<string>, "has">) {
  const byId = new Map(entries.map(entry => [entry.pluginId, entry]));
  const dependencies = new Map(entries.map(entry => [entry.pluginId, requiredDependencies(entry)]));
  const pending = new Set<string>();
  const viable = new Map<string, boolean>();
  const canLoad = (id: string): boolean => {
    const known = viable.get(id);
    if (known !== undefined) return known;
    if (pending.has(id) || !byId.has(id) || suppressed?.has(id)) return false;
    pending.add(id);
    const eligible = dependencies.get(id)!.every(dependency => {
      const version = byId.get(dependency.pluginId)?.version;
      return (dependency.version === undefined || version === undefined || versionSatisfies(version, dependency.version)) && canLoad(dependency.pluginId);
    });
    pending.delete(id);
    viable.set(id, eligible);
    return eligible;
  };
  const selectedIds = new Set(selected);
  const blocked: string[] = [];
  const closure = new Map<string, PluginRegistryEntry>();
  const include = (id: string): void => {
    if (closure.has(id)) return;
    const entry = byId.get(id);
    const required = dependencies.get(id);
    if (!entry || !required) throw new Error(`plugin dependency ${id} is unavailable`);
    closure.set(id, { ...entry, dependencies: required });
    for (const dependency of required) include(dependency.pluginId);
  };
  for (const id of selectedIds) {
    if (active.has(id) && !reloadSelected) continue;
    if (canLoad(id)) include(id);
    else blocked.push(id);
  }
  const { order, errors } = resolvePluginLoadOrder([...closure.values()]);
  if (errors.length) throw new Error(`plugin dependency graph: ${JSON.stringify(errors)}`);
  const load = order.filter(id => !active.has(id) || (reloadSelected && selectedIds.has(id)));
  const prerequisites = new Map(load.map(id => [id, dependencies.get(id)!.map(dependency => dependency.pluginId)]));
  return { load, blocked: blocked.sort(), prerequisites };
}

/** 🪝️ Orders retirement while retaining required paths from live protected owners. */
export function planPluginGroupUnload(entries: readonly PluginRegistryEntry[], selected: readonly string[], active: ReadonlySet<string>, protectedIds: ReadonlySet<string>): { unload: string[]; blocked: string[] } {
  const selectedIds = new Set(selected);
  const byId = new Map(entries.map(entry => [entry.pluginId, entry]));
  const pending = [...protectedIds, ...[...active].filter(id => !selectedIds.has(id))];
  const retained = new Set(pending);
  for (const id of pending) {
    const entry = byId.get(id);
    if (!entry) continue;
    for (const { pluginId } of requiredDependencies(entry)) {
      if (retained.has(pluginId)) continue;
      retained.add(pluginId);
      pending.push(pluginId);
    }
  }
  const removable = new Set([...selectedIds].filter(id => active.has(id) && !retained.has(id)));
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
    blocked: [...selectedIds].filter(id => retained.has(id)).sort(),
  };
}

/** 🛡️ Keeps selected owners and their resident prerequisites while those owners have live work. */
export function planPluginGroupReloadBlocked(entries: readonly PluginRegistryEntry[], selected: readonly string[], active: ReadonlySet<string>, protectedIds: ReadonlySet<string>): string[] {
  const byId = new Map(entries.map(entry => [entry.pluginId, entry]));
  const seen = new Set<string>(), pending = [...protectedIds];
  for (const id of pending) {
    if (seen.has(id) || !active.has(id)) continue;
    seen.add(id);
    const entry = byId.get(id);
    if (entry) for (const dependency of requiredDependencies(entry)) pending.push(dependency.pluginId);
  }
  return [...new Set(selected.filter(id => seen.has(id)))].sort();
}

/** 🧷️ Keeps a failed replacement and its linked selected owners on their admitted versions. */
function linkedPluginReplacementClosure(
  entries: readonly Pick<PluginRegistryEntry, "pluginId" | "dependencies">[],
  selected: ReadonlySet<string>,
  failures: ReadonlySet<string>,
): ReadonlySet<string> {
  const adjacent = new Map([...selected].map(id => [id, new Set<string>()]));
  for (const entry of entries) {
    const peers = adjacent.get(entry.pluginId);
    if (!peers) continue;
    for (const dependency of requiredDependencies(entry)) {
      const reverse = adjacent.get(dependency.pluginId);
      if (!reverse) continue;
      peers.add(dependency.pluginId);
      reverse.add(entry.pluginId);
    }
  }
  const blocked = new Set(failures);
  const pending = [...failures];
  for (const id of pending) {
    for (const peer of adjacent.get(id) ?? []) {
      if (blocked.has(peer)) continue;
      blocked.add(peer);
      pending.push(peer);
    }
  }
  return blocked;
}

type ResidentPluginNode = Parameters<typeof resolvePluginLoadOrder>[0][number];

/** 🧰️ Selects independently admissible replacements while retaining each rejected dependency branch. */
export function planPluginGroupReplacement(
  active: readonly ResidentPluginNode[],
  staged: readonly ResidentPluginNode[],
  selected: ReadonlySet<string>,
  failures: ReadonlySet<string>,
) {
  const graphOwners = [...active, ...staged];
  const residentSelected = new Set(active.map(node => node.pluginId).filter(id => selected.has(id)));
  const stagedIds = new Set(staged.map(node => node.pluginId));
  const deferred = new Set(failures);
  let graphRefused = false;
  for (;;) {
    const blocked = linkedPluginReplacementClosure(graphOwners, residentSelected, deferred);
    const roots = [...selected].filter(id => stagedIds.has(id) && !blocked.has(id));
    const available = new Map(active.map(node => [node.pluginId, node]));
    for (const candidate of staged) if (!blocked.has(candidate.pluginId)) available.set(candidate.pluginId, candidate);
    const admission = planPluginGroupLoad([...available.values()].map(node => ({ ...node, moduleUrl: "" })), roots, new Set());
    if (admission.blocked.length) {
      for (const id of admission.blocked) deferred.add(id);
      graphRefused = true;
      continue;
    }
    const claims = new Set(admission.load);
    const candidates = staged.filter(node => claims.has(node.pluginId) && !blocked.has(node.pluginId));
    if (candidates.length === 0) return { candidates, blocked, graphRefused };
    const ids = new Set(candidates.map(node => node.pluginId));
    const proposed = [...active.filter(node => !ids.has(node.pluginId)), ...candidates];
    const { errors } = resolvePluginLoadOrder(proposed.map(node => ({ ...node, dependencies: requiredDependencies(node) })));
    if (errors.length === 0) return { candidates, blocked, graphRefused };
    for (const error of errors) {
      const related = (error.code === "transaction.cycle" ? error.members : [error.pluginId, error.dependsOn]).filter(id => ids.has(id));
      if (related.length === 0) return null;
      for (const id of related) deferred.add(id);
    }
    graphRefused = true;
  }
}
