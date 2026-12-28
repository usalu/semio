/** 📦️ Stored content that comes with the app: a fixed table of content roots and the app's own files behind them. A demand for
 * such a root is answered from the file, checked like any arriving blob, into the one browser blob store. */
import { ByteTreeJob } from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";
import type { BlobInputV1 } from "../🧱️blob-cache/🧬️schema/🟦️.ts";
import type { BrowserBlobStore } from "../🧱️blob-cache/🗄️store/🟦️.ts";

export type ShippedRoot = Readonly<{ root: string; byteSize: number; url: () => URL }>;
export type ShippedRootStore = Pick<BrowserBlobStore, "get" | "pin">;
export type ShippedRootPorts = Readonly<{ store: ShippedRootStore; read: (url: URL) => Promise<Uint8Array>; roots?: readonly ShippedRoot[] }>;

/** 🗂️ The files the app ships. Nothing outside this table is ever served from the app. */
export const SHIPPED_ROOTS: readonly ShippedRoot[] = Object.freeze([
  { root: "a246178531281cee3dc1e06583c5c3390d507448a9827a6887b095b674bf961b", byteSize: 16_437_364, url: () => new URL("../../../../../📓️print/🖼️assets/🔤️font/🌏️noto-sans-cjk-sc/🌏️NotoSansCJKsc-Regular.otf", import.meta.url) },
]);

/** 🚚️ Serves shipped roots. `serves` says whether a demanded hash is one; `provide` puts the whole file into the store,
 * pinned so that it is never collected, and refuses a file whose size or root differ. Concurrent demands share one read. */
export function createShippedRoots({ store, read, roots = SHIPPED_ROOTS }: ShippedRootPorts) {
  const table = new Map(roots.map(entry => [entry.root, entry])), pending = new Map<string, Promise<void>>();

  async function load({ root, byteSize, url }: ShippedRoot): Promise<void> {
    if (await store.get(root)) return;
    const bytes = await read(url());
    if (bytes.length !== byteSize) throw new Error("blob.corrupt");
    const tree = new ByteTreeJob(byteSize), blobs: BlobInputV1[] = [];
    for (let at = 0, length = tree.nextLength; length !== undefined; at += length, length = tree.nextLength) {
      const chunk = bytes.subarray(at, at + length);
      blobs.push({ hash: tree.push(chunk), mediaType: "application/octet-stream", bytes: chunk });
    }
    const finished = tree.finish();
    if (finished.reference.root !== root) throw new Error("blob.corrupt");
    blobs.push({ hash: root, mediaType: "application/octet-stream", bytes: finished.root });
    await store.pin(`shipped:${root}`, blobs);
  }

  return {
    serves: (hash: string): boolean => table.has(hash),
    provide(hash: string): Promise<void> {
      const entry = table.get(hash);
      if (!entry) return Promise.reject(new Error("blob.absent"));
      let running = pending.get(hash);
      if (!running) {
        running = load(entry).finally(() => pending.delete(hash));
        pending.set(hash, running);
      }
      return running;
    },
  };
}
