import type { BrowserLibraryV1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";

/** 📛️ Publish only the latest live name for this document. */
export function observeBrowserDocumentNameV1(library: Pick<BrowserLibraryV1, "list" | "subscribe">, key: string, publish: (name: string | null) => void, publishOrigin?: (origin: string | null) => void): () => void {
  let revision = 0;
  const refresh = () => {
    const current = ++revision;
    const commit = (name: string | null) => { if (revision === current) publish(name); };
    void library.list().then(entries => {
      const found = entries.find(entry => entry.id === key);
      commit(found?.name ?? null);
      if (revision === current) publishOrigin?.(found?.origin ?? null);
    }, () => commit(null));
  };
  const stop = library.subscribe(refresh);
  refresh();
  return () => { revision++; stop(); };
}
