/** 📥️ Captures the same bound entry the archive loader will use and schedules a committed typed replacement. */
export function captureReplacementPersistenceV1<Plugin, Entry extends { readonly plugin: Plugin; readonly session: { readonly instanceId: number }; readonly persistence: { published(): Promise<void> } }>(
  entries: Map<string, Entry>, plugin: Plugin, instanceId: number, typed: boolean, current: () => boolean, fail: (key: string, entry: Entry, error: unknown) => void,
): (loaded: boolean) => void {
  const owned = typed ? [...entries].find(([, entry]) => entry.plugin === plugin && entry.session.instanceId === instanceId) : undefined;
  return (loaded) => {
    if (!loaded || !current() || owned === undefined || entries.get(owned[0]) !== owned[1]) return;
    void owned[1].persistence.published().catch(error => fail(owned[0], owned[1], error));
  };
}
