import { SPAWNED_WINDOW_SEPARATOR, spawnedIdOfWindowInstanceV1 } from "../../🐚️Shell/🗃️state-shapes/program-owner.ts";

type Program = Readonly<{ pluginId: string; instanceId: number; app: Readonly<{ id: string }> }>;
type Spawned = Readonly<{ id: string; pluginId: string; instanceId: number; appId: string }>;

/** 🎯️ Addresses interaction output only to its still-live originating program and window. */
export function interactionTargetV1(primary: Program | null, spawned: readonly Spawned[], source: Program, addressedWindowId?: string, publishedWindowId?: string): { readonly program: string | null; readonly windowId?: string } | null {
  const same = (pluginId: string, appId: string, instanceId: number) => source.pluginId === pluginId && source.app.id === appId && source.instanceId === instanceId;
  const primaryOwner = primary !== null && same(primary.pluginId, primary.app.id, primary.instanceId);
  const matches = primaryOwner ? [] : spawned.filter(entry => same(entry.pluginId, entry.appId, entry.instanceId));
  if (!primaryOwner && matches.length !== 1) return null;
  const program = primaryOwner ? null : matches[0]!.id;
  const ids = spawned.map(entry => entry.id);
  if (addressedWindowId !== undefined) {
    if (!addressedWindowId || (program === null ? addressedWindowId.includes(SPAWNED_WINDOW_SEPARATOR) : spawnedIdOfWindowInstanceV1(addressedWindowId, ids) !== program)) return null;
    return { program, windowId: addressedWindowId };
  }
  if (publishedWindowId === undefined) return { program };
  if (!publishedWindowId || publishedWindowId.includes(SPAWNED_WINDOW_SEPARATOR)) return null;
  return { program, windowId: program === null ? publishedWindowId : `${program}${SPAWNED_WINDOW_SEPARATOR}${publishedWindowId}` };
}
