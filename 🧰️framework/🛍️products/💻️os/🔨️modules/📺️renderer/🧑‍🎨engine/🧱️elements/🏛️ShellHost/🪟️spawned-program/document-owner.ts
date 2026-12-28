type Program = Readonly<{ pluginId: string; appId: string; instanceId: number }>;
type DocumentEntry = Readonly<{ session: Readonly<{ pluginId: string; instanceId: number; app: Readonly<{ id: string }> }> }>;

/** 🪪️ A native instance number is local to its plugin. Ambiguous owners cannot receive an import. */
export function uniqueProgramDocumentV1<T extends DocumentEntry>(entries: Iterable<T>, owner: Program): T | null {
  let found: T | null = null;
  for (const entry of entries) {
    const { session } = entry;
    if (session.pluginId !== owner.pluginId || session.app.id !== owner.appId || session.instanceId !== owner.instanceId) continue;
    if (found) return null;
    found = entry;
  }
  return found;
}
