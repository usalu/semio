/** 🫙️ Where a mesh loader reads a model that a scene names by reference: the file is read blob by blob from this device's
 * store, asking the shared sources for what is missing, and handed to the loader as an object URL.
 * @see ../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts */
import { parseByteFileUrl, readByteFile } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { fetchWantedBlobBytes } from "../../../../../🏪️store/👷️worker/🫧️blob-transfer/🙋️want/🟦️.ts";
import { browserBlobStore, type BrowserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

export type ByteFileSourceHost = Readonly<{ store: Pick<BrowserBlobStore, "get">; missing: typeof fetchWantedBlobBytes }>;

type Entry = { pending: Promise<void>; url?: string; error?: unknown; read: number; total: number };

/** 🗃️ One object URL per named file for as long as the page lives; a failed read is forgotten so that it can be asked again.
 * `suspend` answers in the React Suspense way: the URL, or a thrown promise, or the thrown failure. */
export function byteFileSources(host: () => ByteFileSourceHost) {
  const entries = new Map<string, Entry>();
  const open = (url: string): Entry => {
    const known = entries.get(url);
    if (known) return known;
    const file = parseByteFileUrl(url);
    if (file === null) throw new Error(`not a byte file URL: ${url}`);
    const entry: Entry = { pending: Promise.resolve(), read: 0, total: file.byteSize };
    entries.set(url, entry);
    entry.pending = (async () => {
      const { store, missing } = host();
      const load = async (hash: string) => (await store.get(hash))?.bytes ?? (await missing(hash, async () => (await store.get(hash))?.bytes));
      const bytes = await readByteFile(file, load, { progress: (read) => (entry.read = read) });
      entry.url = URL.createObjectURL(new Blob([bytes as BlobPart]));
    })().catch((error: unknown) => {
      entry.error = error;
    });
    return entry;
  };
  return {
    async load(url: string): Promise<string> {
      const entry = open(url);
      await entry.pending;
      if (entry.url !== undefined) return entry.url;
      entries.delete(url);
      throw entry.error;
    },
    suspend(url: string): string {
      const entry = open(url);
      if (entry.url !== undefined) return entry.url;
      if (entry.error === undefined) throw entry.pending;
      entries.delete(url);
      throw entry.error;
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
