/** 🗄️ The browser folder over IndexedDB, Web Locks and BroadcastChannel; one instance per page or worker.
 * @see https://w3c.github.io/IndexedDB/#transaction-durability-hint */
import { browserBlobStore } from "../../../🧱️blob-cache/🗄️store/🟦️.ts";
import { BROWSER_DOCUMENT_CHANNEL, browserBlobHolderV1, browserFolderV1, type BrowserDocumentChannelV1, type BrowserDocumentEventV1, type BrowserDocumentHeadV1, type BrowserDocumentMessageV1, type BrowserDocumentRecordsV1, type BrowserFolderV1 } from "../🟦️.ts";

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
    archive: (key) => read<Uint8Array | undefined>(ARCHIVES, (store) => store.get(key)),
    commit: (head, archive) =>
      write([HEADS, ARCHIVES], (transaction) => {
        transaction.objectStore(HEADS).put(head);
        transaction.objectStore(ARCHIVES).put(archive, head.key);
      }),
    remove: (event) =>
      write([HEADS, ARCHIVES, EVENTS], (transaction) => {
        transaction.objectStore(HEADS).delete(event.key);
        transaction.objectStore(ARCHIVES).delete(event.key);
        transaction.objectStore(EVENTS).add(event);
      }),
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

let shared: BrowserFolderV1 | undefined;

export function sharedBrowserFolderV1(): BrowserFolderV1 {
  const blobs = browserBlobStore({ factory: globalThis.indexedDB });
  return (shared ??= browserFolderV1({ records: indexedDbDocumentRecordsV1(globalThis.indexedDB), locks: globalThis.navigator?.locks, channel: broadcastDocumentChannelV1(), now: Date.now, forget: (key) => blobs.acknowledge(browserBlobHolderV1(key)) }));
}
