export type DocumentProgramV1 = Readonly<{ pluginId: string; appId: string; instanceId: number }>;
export type DocumentEntryV1 = Readonly<{ session: Readonly<{ pluginId: string; instanceId: number; app: Readonly<{ id: string }> }> }>;

/** 🪪️ A document belongs to one app instance within a plugin. */
export function programOwnsDocumentV1(owner: DocumentProgramV1, { session }: DocumentEntryV1): boolean {
  return session.pluginId === owner.pluginId && session.app.id === owner.appId && session.instanceId === owner.instanceId;
}

/** 🔎 Find one exact owner across window, import and runtime projections. */
export function uniqueProgramEntryV1<T extends object>(entries: Iterable<T>, owner: DocumentProgramV1, document: (entry: T) => DocumentEntryV1 | null): T | null {
  let found: T | null = null;
  for (const entry of entries) {
    const candidate = document(entry);
    if (!candidate || !programOwnsDocumentV1(owner, candidate)) continue;
    if (found) return null;
    found = entry;
  }
  return found;
}

export function uniqueProgramDocumentV1<T extends DocumentEntryV1>(entries: Iterable<T>, owner: DocumentProgramV1): T | null {
  return uniqueProgramEntryV1(entries, owner, entry => entry);
}

/** 🗃️ A missing attachment is undefined. Ambiguous browser targets return null. */
export function uniqueLibraryAttachmentV1<T extends DocumentEntryV1 & { readonly persistenceBindings: readonly { readonly kind: string; readonly key?: unknown }[] }>(
  entries: Iterable<readonly [string, T]>, owner: DocumentProgramV1, key: string | null,
): readonly [string, T] | null | undefined {
  let found: readonly [string, T] | undefined;
  for (const pair of entries) {
    const entry = pair[1];
    if (!programOwnsDocumentV1(owner, entry)) continue;
    for (const binding of entry.persistenceBindings) {
      if (binding.kind !== "browser" || (key !== null && binding.key !== key)) continue;
      if (found) return null;
      found = pair;
    }
  }
  return found;
}
