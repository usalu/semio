/** 🫙️ Where a mesh loader reads a model that a scene names by reference: the file is read blob by blob from this device's
 * store, asking the shared sources for what is missing, and handed to the loader as an object URL.
 * @see ../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts */
import { worldMeshProgressEvents } from "../⏳️mesh-loading/📏️progress/🟦️.ts";
import { parseByteFileUrl, visitByteFileBlobs } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { fetchWantedBlobBytes } from "../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts";
import { browserBlobStore, type BrowserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

export type ByteFileSourceHost = Readonly<{ store: Pick<BrowserBlobStore, "get">; missing: typeof fetchWantedBlobBytes }>;

type Entry = {
  pending: Promise<void>;
  controller: AbortController;
  settled: boolean;
  url?: string;
  error?: unknown;
  read: number;
  total: number;
};

/** 🗃️ Shares a replicated byte-file read until its last consumer releases it. Unleased object URLs are kept within the page cache budget. */
export function byteFileSources(host: () => ByteFileSourceHost, limits: Readonly<{ maxBytes: number; maxEntries: number }> = { maxBytes: 256 * 1024 * 1024, maxEntries: 128 }) {
  const entries = new Map<string, Entry>();
  const owners = new Map<string, number>();
  const listeners = new Set<(source: string, object: string) => void>();
  let trimming = false;
  const trim = () => {
    if (trimming) return;
    trimming = true;
    try {
      for (;;) {
        let count = 0, bytes = 0;
        let candidate: [string, Entry] | undefined;
        for (const [source, entry] of entries) {
          if (entry.url === undefined) continue;
          count++;
          bytes += entry.total;
          if (!candidate && !owners.has(source)) candidate = [source, entry];
        }
        if ((count <= limits.maxEntries && bytes <= limits.maxBytes) || !candidate) return;
        const [source, entry] = candidate;
        entries.delete(source);
        const object = entry.url!;
        URL.revokeObjectURL(object);
        for (const listener of listeners) listener(source, object);
        worldMeshProgressEvents.update();
      }
    } finally { trimming = false; }
  };
  const touch = (url: string, entry: Entry) => { entries.delete(url); entries.set(url, entry); };
  const retain = (url: string) => {
    owners.set(url, (owners.get(url) ?? 0) + 1);
    const known = entries.get(url);
    if (known) touch(url, known);
    let active = true;
    return () => {
      if (!active) return;
      active = false;
      const count = owners.get(url)!;
      if (count > 1) {
        owners.set(url, count - 1);
        return;
      }
      owners.delete(url);
      const entry = entries.get(url);
      if (!entry) return;
      if (entry.url) { queueMicrotask(trim); return; }
      queueMicrotask(() => {
        if (owners.has(url) || entries.get(url) !== entry || entry.url) return;
        entries.delete(url);
        worldMeshProgressEvents.update();
        if (!entry.settled) entry.controller.abort();
      });
    };
  };
  const openEntry = (url: string): Entry => {
    const known = entries.get(url);
    if (known) { touch(url, known); return known; }
    const file = parseByteFileUrl(url);
    if (file === null) throw new Error(`not a byte file URL: ${url}`);
    const controller = new AbortController();
    const entry: Entry = { pending: Promise.resolve(), controller, settled: false, read: 0, total: file.byteSize };
    entries.set(url, entry);
    worldMeshProgressEvents.update();
    const signal = controller.signal;
    entry.pending = (async () => {
      const { store, missing } = host();
      const stored = async (hash: string) => {
        const bytes = (await store.get(hash))?.bytes;
        signal.throwIfAborted();
        return bytes;
      };
      const load = async (hash: string) => (await stored(hash)) ?? (await missing(hash, () => stored(hash), signal));
      const parts: Blob[] = [];
      await visitByteFileBlobs(file, load, (link, bytes) => {
        if (link.kind !== "chunk") return;
        parts.push(new Blob([bytes as BlobPart]));
        entry.read += bytes.byteLength;
        worldMeshProgressEvents.update();
      }, signal);
      signal.throwIfAborted();
      entry.url = URL.createObjectURL(new Blob(parts));
    })().catch((error: unknown) => {
      entry.error = error;
    }).finally(() => {
      entry.settled = true;
      worldMeshProgressEvents.update();
    });
    return entry;
  };
  const waitForUrl = async (url: string, signal?: AbortSignal): Promise<string> => {
    signal?.throwIfAborted();
    const entry = openEntry(url);
    if (signal && !entry.settled) {
      let abortListener: () => void = () => {};
      await new Promise<void>((resolve, reject) => {
        abortListener = () => reject(signal.reason);
        signal.addEventListener("abort", abortListener, { once: true });
        if (signal.aborted) abortListener();
        void entry.pending.then(resolve, reject);
      }).finally(() => signal.removeEventListener("abort", abortListener));
    } else await entry.pending;
    signal?.throwIfAborted();
    if (entry.url !== undefined) return entry.url;
    throw entry.error;
  };
  return {
    retain,
    onEvicted(listener: (source: string, object: string) => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    open(url: string) {
      const release = retain(url);
      const controller = new AbortController();
      return {
        ready: waitForUrl(url, controller.signal),
        release() { controller.abort(); release(); },
      };
    },
    async load(url: string, signal?: AbortSignal): Promise<string> {
      signal?.throwIfAborted();
      const release = retain(url);
      try { return await waitForUrl(url, signal); }
      finally { queueMicrotask(release); }
    },
    suspend(url: string): string {
      if (!owners.has(url)) throw new Error("a byte file suspension requires a lease");
      const entry = openEntry(url);
      if (entry.url !== undefined) return entry.url;
      if (!entry.settled) throw entry.pending;
      throw entry.error;
    },
    resetFailed(url: string): void {
      const entry = entries.get(url);
      if (entry?.settled && !entry.url) entries.delete(url);
    },
    resolvedUrl(url: string): string | undefined { return entries.get(url)?.url; },
    downloading(url: string) {
      const entry = entries.get(url);
      return entry && !entry.settled ? { key: url, read: entry.read, total: entry.total } : undefined;
    },
    progress(url: string): Readonly<{ read: number; total: number }> | undefined {
      const entry = entries.get(url);
      return entry && { read: entry.read, total: entry.total };
    },
  };
}

let device: ByteFileSourceHost | undefined;
/** 📚️ The page's sources, over the browser blob store the guest and the sync worker share. */
export const pageByteFileSources = byteFileSources(() => (device ??= { store: browserBlobStore({ factory: globalThis.indexedDB }), missing: fetchWantedBlobBytes }));
