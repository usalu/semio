export type WorldMeshDownload = { readonly key: string; readonly read: number; readonly total: number };

export interface WorldMeshProgress {
  readonly subscribe: (listener: () => void) => () => void;
  readonly revision: () => number;
  readonly active: (source: string) => readonly WorldMeshDownload[] | undefined;
}

/** 🧮️ Totals active downloads once per transport key, only when every pending source has known lengths. */
export function worldMeshDownloadProgress(
  sources: Iterable<string>,
  active: WorldMeshProgress["active"],
): { readonly read: number; readonly total: number } | undefined {
  const keys = new Set<string>();
  let read = 0, total = 0;
  for (const source of sources) {
    const downloads = active(source);
    if (!downloads?.length) return undefined;
    for (const download of downloads) {
      if (keys.has(download.key)) continue;
      keys.add(download.key);
      if (!Number.isSafeInteger(download.total) || !Number.isSafeInteger(download.read)
        || download.total <= 0 || download.read < 0 || download.read > download.total) return undefined;
      read += download.read;
      total += download.total;
      if (!Number.isSafeInteger(total)) return undefined;
    }
  }
  return total > 0 ? { read, total } : undefined;
}

const listeners = new Set<() => void>();
let revision = 0;
let scheduled = false;

/** 🎞️ Delivers progress to status panes at most once per browser frame. */
export const worldMeshProgressEvents = {
  subscribe(listener: () => void) {
    listeners.add(listener);
    return () => { listeners.delete(listener); };
  },
  revision: () => revision,
  update() {
    revision++;
    if (scheduled || listeners.size === 0) return;
    scheduled = true;
    const publish = () => {
      scheduled = false;
      listeners.forEach(listener => listener());
    };
    if (typeof requestAnimationFrame === "function") requestAnimationFrame(publish);
    else queueMicrotask(publish);
  },
};
