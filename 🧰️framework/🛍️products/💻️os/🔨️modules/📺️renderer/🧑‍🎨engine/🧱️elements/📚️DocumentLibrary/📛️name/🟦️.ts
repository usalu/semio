type NameLibraryV1 = Readonly<{ list(): Promise<readonly Readonly<{ id: string; name: string }>[]>; subscribe(listener: () => void): () => void }>;

/** 🪧️ Observes one document name without allowing older reads to replace newer updates. */
export function observeBrowserDocumentNameV1(library: NameLibraryV1, key: string, receive: (name: string | null) => void): () => void {
 let live = true, sequence = 0;
 const refresh = (): void => {
  const turn = ++sequence;
  void library.list().then(rows => { if (live && turn === sequence) receive(rows.find(row => row.id === key)?.name ?? null); }, () => { if (live && turn === sequence) receive(null); });
 };
 const stop = library.subscribe(refresh);
 refresh();
 return () => { live = false; stop(); };
}
