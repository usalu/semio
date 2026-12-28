type BrowserDocumentNamePort = Readonly<{
  list(): Promise<readonly Readonly<{ id: string; name: string }>[]>;
  subscribe(listener: (change: Readonly<{ id: string; revision: number | null }>) => void): () => void;
}>;

/** 🏷️ Observes the current stored title without allowing an older read to win a rename race. */
export function observeBrowserDocumentNameV1(key: string, open: () => Promise<BrowserDocumentNamePort>, onName: (name: string | undefined) => void): () => void {
  let live = true;
  let revision = 0;
  let unsubscribe: (() => void) | undefined;

  void open().then(port => {
    if (!live) return;
    const refresh = (): void => {
      const expected = ++revision;
      void port.list().then(rows => {
        if (live && revision === expected) onName(rows.find(row => row.id === key)?.name || undefined);
      }, () => undefined);
    };
    unsubscribe = port.subscribe(change => { if (change.id === key && change.revision === null) refresh(); });
    refresh();
  }).catch(() => undefined);

  return () => {
    live = false;
    unsubscribe?.();
  };
}
