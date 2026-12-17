/** 📇️ Committed document identities and revision notifications for one shell session map. */
type Owner = { readonly documentId: string; readonly session: { readonly pluginId: string; readonly app: { readonly id: string }; readonly instanceId: number } };
type Revision = { value: number; listeners: Set<() => void>; committed: WeakSet<object> };
const revisions = new WeakMap<object, Revision>();

function revision(map: object): Revision {
  let value = revisions.get(map);
  if (value === undefined) { value = { value: 0, listeners: new Set(), committed: new WeakSet() }; revisions.set(map, value); }
  return value;
}

/** 🔔️ Publishes a changed session map to every census subscriber. */
export function notifyDocumentCensusV1(map: object): void {
  const state = revision(map);
  state.value++;
  for (const listener of state.listeners) listener();
}

/** ✅️ Marks an owner committed only if it still belongs to the live map. */
export function commitDocumentCensusV1<T extends Owner>(map: Map<string, T>, owner: T): void {
  if (![...map.values()].includes(owner)) return;
  revision(map).committed.add(owner);
  notifyDocumentCensusV1(map);
}

/** 📈️ Gives React a stable revision for the shell's live map. */
export function documentCensusRevisionV1(map: object): number { return revision(map).value; }

/** 📣️ Subscribes one census to committed owner changes. */
export function subscribeDocumentCensusV1(map: object, listener: () => void): () => void {
  const state = revision(map);
  state.listeners.add(listener);
  return () => { state.listeners.delete(listener); };
}

/** 🪪️ Returns a canonical id only for one committed exact program owner. */
export function committedDocumentIdV1<T extends Owner>(map: Map<string, T>, pluginId: string, appId: string, instanceId: number): string | undefined {
  let found: string | undefined;
  for (const owner of map.values()) {
    if (!revision(map).committed.has(owner) || owner.documentId.length === 0 || owner.session.pluginId !== pluginId || owner.session.app.id !== appId || owner.session.instanceId !== instanceId) continue;
    if (found !== undefined) return undefined;
    found = owner.documentId;
  }
  return found;
}
