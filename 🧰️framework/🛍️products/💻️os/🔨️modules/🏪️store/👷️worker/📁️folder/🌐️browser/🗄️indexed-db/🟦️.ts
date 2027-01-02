/** 🗄️ The browser folder over IndexedDB, Web Locks and BroadcastChannel; one instance per page or worker.
 * @see https://w3c.github.io/IndexedDB/#transaction-durability-hint */
import { browserBlobStore } from "../../../🧱️blob-cache/🗄️store/🟦️.ts";
import { BROWSER_DOCUMENT_CHANNEL, browserBlobHolderV1, browserFolderV1, sameBrowserSavedCopyV1, type BrowserDocumentChannelV1, type BrowserDocumentEventV1, type BrowserDocumentHeadV1, type BrowserDocumentMessageV1, type BrowserDocumentRecordsV1, type BrowserFolderV1 } from "../🟦️.ts";

export const BROWSER_DOCUMENT_DATABASE = "semio-browser-documents";
const HEADS = "heads", ARCHIVES = "archives", EVENTS = "events";

const request = <T>(pending: IDBRequest): Promise<T> =>
  new Promise((resolve, reject) => {
    pending.onsuccess = () => resolve(pending.result as T);
    pending.onerror = () => reject(pending.error);
  });

export function indexedDbDocumentRecordsV1(factory: IDBFactory): BrowserDocumentRecordsV1 {
  let database: Promise<IDBDatabase> | undefined;
  const open = (): Promise<IDBDatabase> =>
    (database ??= new Promise<IDBDatabase>((resolve, reject) => {
      const opening = factory.open(BROWSER_DOCUMENT_DATABASE, 1);
      opening.onupgradeneeded = () => {
        opening.result.createObjectStore(HEADS, { keyPath: "key" });
        opening.result.createObjectStore(ARCHIVES);
        opening.result.createObjectStore(EVENTS, { autoIncrement: true });
      };
      opening.onsuccess = () => {
        opening.result.onversionchange = () => {
          opening.result.close();
          database = undefined;
        };
        resolve(opening.result);
      };
      opening.onerror = () => reject(opening.error);
    }).catch((error) => {
      database = undefined;
      throw error;
    }));
  const read = async <T>(store: string, body: (store: IDBObjectStore) => IDBRequest): Promise<T> => request<T>(body((await open()).transaction(store, "readonly").objectStore(store)));
  const write = async (stores: string[], body: (transaction: IDBTransaction) => void): Promise<void> => {
    const transaction = (await open()).transaction(stores, "readwrite", { durability: "strict" });
    return new Promise((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
      try {
        body(transaction);
      } catch (error) {
        reject(error);
        transaction.abort();
      }
    });
  };
  return {
    head: (key) => read<BrowserDocumentHeadV1 | undefined>(HEADS, (store) => store.get(key)),
    heads: () => read<BrowserDocumentHeadV1[]>(HEADS, (store) => store.getAll()),
    headPage: async (prefix, after, limit) => {
      const start = prefix + "\n";
      const end = prefix + "0";
      if (after !== null && after >= end) return [];
      const resumed = after !== null && after >= start;
      const keys = IDBKeyRange.bound(resumed ? after : start, end, resumed, true);
      const transaction = (await open()).transaction(HEADS, "readonly");
      return await new Promise<readonly BrowserDocumentHeadV1[]>((resolve, reject) => {
        const heads: BrowserDocumentHeadV1[] = [];
        transaction.oncomplete = () => resolve(heads);
        transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
        const cursor = transaction.objectStore(HEADS).openCursor(keys);
        cursor.onsuccess = () => {
          const row = cursor.result;
          if (!row) return;
          heads.push(row.value as BrowserDocumentHeadV1);
          if (heads.length < limit) row.continue();
        };
      });
    },
    archive: (key) => read<Uint8Array | undefined>(ARCHIVES, (store) => store.get(key)),
    commit: (head, archive) =>
      write([HEADS, ARCHIVES], (transaction) => {
        transaction.objectStore(HEADS).put(head);
        transaction.objectStore(ARCHIVES).put(archive, head.key);
      }),
    commitIfAbsent: async (head, archive) => {
      const transaction = (await open()).transaction([HEADS, ARCHIVES], "readwrite", { durability: "strict" });
      return await new Promise<boolean>((resolve, reject) => {
        let admitted = false, headReady = false, archiveReady = false, existingHead: unknown, existingArchive: unknown;
        const check = (): void => {
          if (!headReady || !archiveReady || existingHead !== undefined || existingArchive !== undefined) return;
          transaction.objectStore(HEADS).add(head);
          transaction.objectStore(ARCHIVES).add(archive, head.key);
          admitted = true;
        };
        transaction.oncomplete = () => resolve(admitted);
        transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
        const headRequest = transaction.objectStore(HEADS).get(head.key), archiveRequest = transaction.objectStore(ARCHIVES).get(head.key);
        headRequest.onsuccess = () => { existingHead = headRequest.result; headReady = true; check(); };
        archiveRequest.onsuccess = () => { existingArchive = archiveRequest.result; archiveReady = true; check(); };
      });
    },
    advancePublication: async (key, generation, payload, state) => {
      const transaction = (await open()).transaction([HEADS], "readwrite", { durability: "strict" });
      return await new Promise<boolean>((resolve, reject) => {
        let advanced = false;
        transaction.oncomplete = () => resolve(advanced);
        transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
        const store = transaction.objectStore(HEADS), lookup = store.get(key);
        lookup.onsuccess = () => {
          const head = lookup.result as BrowserDocumentHeadV1 | undefined;
          if (!head || head.generation !== generation || head.pendingPublication !== payload || head.publicationState !== state) return;
          if (state === "prepared") store.put({ ...head, publicationState: "pending" });
          else { const { pendingPublication: _pending, ...completed } = head; store.put({ ...completed, publicationState: "published" }); }
          advanced = true;
        };
      });
    },
    remove: (event) =>
      write([HEADS, ARCHIVES, EVENTS], (transaction) => {
        transaction.objectStore(HEADS).delete(event.key);
        transaction.objectStore(ARCHIVES).delete(event.key);
        transaction.objectStore(EVENTS).add(event);
      }),
    removeIfUnchanged: async (event, expected) => {
      const transaction = (await open()).transaction([HEADS, ARCHIVES, EVENTS], "readwrite", { durability: "strict" });
      return await new Promise<boolean>((resolve, reject) => {
        let removed = false, headReady = false, archiveReady = false;
        let head: BrowserDocumentHeadV1 | undefined, archive: Uint8Array | undefined;
        const check = (): void => {
          if (!headReady || !archiveReady || !sameBrowserSavedCopyV1(head, archive, expected)) return;
          transaction.objectStore(HEADS).delete(event.key);
          transaction.objectStore(ARCHIVES).delete(event.key);
          transaction.objectStore(EVENTS).add(event);
          removed = true;
        };
        transaction.oncomplete = () => resolve(removed);
        transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
        const headRequest = transaction.objectStore(HEADS).get(event.key);
        const archiveRequest = transaction.objectStore(ARCHIVES).get(event.key);
        headRequest.onsuccess = () => { head = headRequest.result as BrowserDocumentHeadV1 | undefined; headReady = true; check(); };
        archiveRequest.onsuccess = () => { archive = archiveRequest.result as Uint8Array | undefined; archiveReady = true; check(); };
      });
    },
    append: (event) => write([EVENTS], (transaction) => void transaction.objectStore(EVENTS).add(event)),
    events: () => read<BrowserDocumentEventV1[]>(EVENTS, (store) => store.getAll()),
  };
}

export function broadcastDocumentChannelV1(): BrowserDocumentChannelV1 {
  const channel = new BroadcastChannel(BROWSER_DOCUMENT_CHANNEL);
  return {
    post: (message) => channel.postMessage(message),
    listen(listener) {
      const receive = (event: MessageEvent): void => listener(event.data as BrowserDocumentMessageV1);
      channel.addEventListener("message", receive);
      return () => channel.removeEventListener("message", receive);
    },
  };
}

export const BROWSER_DERIVED_DATABASE = "semio-pictures";
const DERIVED = "pictures";

/** ♻️ Records that can be made again from a saved document, in their own database: the first thing to go when storage runs short. */
export function indexedDbDerivedRecordsV1<T extends Readonly<{ key: string }>>(factory: IDBFactory) {
  const run = async <R>(mode: IDBTransactionMode, body: (store: IDBObjectStore) => IDBRequest | void): Promise<R> => {
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const opening = factory.open(BROWSER_DERIVED_DATABASE, 1);
      opening.onupgradeneeded = () => void opening.result.createObjectStore(DERIVED, { keyPath: "key" });
      opening.onsuccess = () => resolve(opening.result);
      opening.onerror = () => reject(opening.error);
    });
    try {
      return await new Promise<R>((resolve, reject) => {
        const transaction = database.transaction(DERIVED, mode);
        const pending = body(transaction.objectStore(DERIVED));
        transaction.oncomplete = () => resolve((pending as IDBRequest | undefined)?.result as R);
        transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
      });
    } finally {
      database.close();
    }
  };
  return {
    read: (key: string) => run<T | undefined>("readonly", (store) => store.get(key)),
    list: () => run<T[]>("readonly", (store) => store.getAll()),
    write: (record: T, drop: readonly string[]) =>
      run<void>("readwrite", (store) => {
        for (const key of drop) store.delete(key);
        store.put(record);
      }),
    remove: (key: string) => run<void>("readwrite", (store) => void store.delete(key)),
    clear: () => run<void>("readwrite", (store) => void store.clear()),
  };
}

let shared: BrowserFolderV1 | undefined;

export function sharedBrowserFolderV1(): BrowserFolderV1 {
  const blobs = browserBlobStore({ factory: globalThis.indexedDB });
  const derived = indexedDbDerivedRecordsV1(globalThis.indexedDB);
  return (shared ??= browserFolderV1({ records: indexedDbDocumentRecordsV1(globalThis.indexedDB), locks: globalThis.navigator?.locks, channel: broadcastDocumentChannelV1(), now: Date.now, forget: (key) => Promise.all([blobs.acknowledge(browserBlobHolderV1(key)), derived.remove(key)]), reclaim: () => derived.clear() }));
}
