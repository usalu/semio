/** 🪟️ Separates a spawned instance's own id from the window KIND id it owns. `::` is refused by
 * `isSpacePanelState`'s identifier rule for neither half, so the split is done against the known
 * spawned ids ({@link spawnedIdOfWindowInstanceV1}) rather than by scanning for the separator. */
export const SPAWNED_WINDOW_SEPARATOR = "::";

/** 🪟️ The spawned instance a shell window id belongs to, or `null` for a session window. Resolved
 * against the live spawned ids so a spawned id containing the separator cannot mis-split, and the
 * LONGEST matching id wins for the same reason. */
export function spawnedIdOfWindowInstanceV1(windowId: string, spawnedIds: readonly string[]): string | null {
  let best: string | null = null;
  for (const spawnedId of spawnedIds) {
    if (!windowId.startsWith(`${spawnedId}${SPAWNED_WINDOW_SEPARATOR}`)) continue;
    if (best === null || spawnedId.length > best.length) best = spawnedId;
  }
  return best;
}

type Binding = Readonly<{ id: string; pluginId: string; appId: string; instanceId: number }>;

/** 🧬️ The host slot and the complete identity of its resident editor. */
export function bindingRosterKeyV1(entries: readonly Binding[]): string {
  return JSON.stringify(entries.map(({ id, pluginId, appId, instanceId }) => [id, pluginId, appId, instanceId]));
}

/** 🪦️ Closing a slot and reusing it for another editor both end the old binding. */
export function retiredBindingsV1<T extends Binding>(previous: readonly T[], live: readonly Binding[]): readonly T[] {
  if (previous === live || !previous.length) return [];
  const slots = new Map(live.map(entry => [entry.id, entry]));
  return previous.filter(prior => {
    const next = slots.get(prior.id);
    return !next || next.pluginId !== prior.pluginId || next.appId !== prior.appId || next.instanceId !== prior.instanceId;
  });
}
