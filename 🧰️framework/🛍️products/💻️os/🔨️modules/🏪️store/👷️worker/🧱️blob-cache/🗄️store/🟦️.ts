/** 🫧️ The browser's content-addressed blob store over two IndexedDB stores. `pinned` holds every blob named by something the
 * folder or hub has not acknowledged, under the ids of those holders; it is never evicted and is written with strict
 * durability. `cache` is least-recently-used. Every call is one transaction or a sequence of self-contained ones, so tabs can
 * share a database and a crash leaves either all or nothing of a write. A caller pins blobs first and names them in its log
 * only after `pin` resolved.
 * @see https://w3c.github.io/IndexedDB/#transaction-durability-hint */
import { blake3Hex } from "@semio-tech/framework-hash";
import { unwrapBlob } from "../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { BlobStoreFault, type BlobCollectionOptionsV1, type BlobCollectionV1, type BlobInputV1, type BlobOptionsV1, type BlobPersistenceV1, type BlobProgressV1, type BlobRecordV1, type BlobV1, type CachedBlobRecordV1, type PinnedBlobRecordV1 } from "../🧬️schema/🟦️.ts";

export * from "../🧬️schema/🟦️.ts";

export const BLOB_DATABASE_NAME = "semio-blob-cache";
export const BLOB_DATABASE_VERSION = 1;
export const PINNED_BLOB_STORE = "pinned";
export const CACHED_BLOB_STORE = "cache";
const HOLDERS_INDEX = "holders";
const RECENCY_INDEX = "recency";
/** 💾️ Bytes the evictable store may hold. */
export const BLOB_CACHE_BUDGET_BYTES = 512 * 1024 * 1024;
const VERIFY_SLICE = 32;
const RELEASE_SLICE = 32;
const COLLECT_SLICE = 32;

export type BrowserBlobStoreOptions = Readonly<{
  factory: IDBFactory | undefined;
  storage?: Partial<Pick<StorageManager, "persist" | "persisted">>;
  budget?: number;
  now?: () => number;
}>;
export type BrowserBlobStore = Readonly<{
  pin(holder: string, blobs: readonly BlobInputV1[], options?: BlobOptionsV1): Promise<void>;
  /** 🫴️ When a source holder is specified, only blobs pinned by that holder can be held. */
  hold(holder: string, hashes: readonly string[], options?: BlobOptionsV1 & Readonly<{ sourceHolder?: string }>): Promise<string[]>;
  acknowledge(holder: string, options?: BlobOptionsV1): Promise<Readonly<{ released: number; retained: number }>>;
  cache(blobs: readonly BlobInputV1[], options?: BlobOptionsV1): Promise<void>;
  get(hash: string): Promise<BlobV1 | undefined>;
  holders(): Promise<string[]>;
  collect(live: ReadonlySet<string>, options: BlobCollectionOptionsV1): Promise<BlobCollectionV1>;
}>;

/** 🔒️ Asks the browser not to evict this origin. Browsers expose `persist` to pages only, so a worker reports
 * `unavailable` unless the origin is already persisted. */
export async function requestPersistentStorage(storage: BrowserBlobStoreOptions["storage"] = globalThis.navigator?.storage): Promise<BlobPersistenceV1> {
  try {
    if (await storage?.persisted?.()) return "persisted";
    if (!storage?.persist) return "unavailable";
    return (await storage.persist()) ? "persisted" : "best-effort";
  } catch {
    return "unavailable";
  }
}

const request = <T>(pending: IDBRequest): Promise<T> =>
  new Promise((resolve, reject) => {
    pending.onsuccess = () => resolve(pending.result as T);
    pending.onerror = () => reject(pending.error);
  });

const walk = (pending: IDBRequest<IDBCursor | null>, visit: (cursor: IDBCursor) => void): Promise<void> =>
  new Promise((resolve, reject) => {
    pending.onsuccess = () => {
      const cursor = pending.result;
      if (!cursor) return resolve();
      visit(cursor);
      cursor.continue();
    };
    pending.onerror = () => reject(pending.error);
  });

const slice = () => new Promise<void>(resolve => setTimeout(resolve, 0));
const unmarked = ({ unreferencedAt: _, ...record }: PinnedBlobRecordV1): PinnedBlobRecordV1 => record;
const quota = (error: unknown): boolean => (error as { name?: string } | null)?.name === "QuotaExceededError";

function verified(blob: BlobInputV1): BlobRecordV1 {
  const bytes = blob.bytes.slice(), encoding = blob.encoding ?? "raw";
  try {
    if (encoding === "deflate") unwrapBlob(encoding, bytes, blob.hash);
    else if (blake3Hex(bytes) !== blob.hash) throw new BlobStoreFault("blob.hash-mismatch", blob.hash);
  } catch (error) {
    throw new BlobStoreFault("blob.hash-mismatch", blob.hash, error);
  }
  return { hash: blob.hash, mediaType: blob.mediaType, encoding, size: bytes.byteLength, bytes: bytes.buffer };
}

function reporter(phase: BlobProgressV1["phase"], sizes: readonly number[], options: BlobOptionsV1): () => void {
  const totalBytes = sizes.reduce((sum, size) => sum + size, 0);
  let completed = 0, completedBytes = 0;
  return () => {
    completedBytes += sizes[completed]!;
    options.onProgress?.({ phase, completed: ++completed, total: sizes.length, completedBytes, totalBytes });
  };
}

async function admit(blobs: readonly BlobInputV1[], options: BlobOptionsV1): Promise<BlobRecordV1[]> {
  const report = reporter("verify", blobs.map(blob => blob.bytes.byteLength), options), records: BlobRecordV1[] = [];
  for (const blob of blobs) {
    if (records.length % VERIFY_SLICE === VERIFY_SLICE - 1) await slice();
    options.signal?.throwIfAborted();
    records.push(verified(blob));
    report();
  }
  return records;
}

export function browserBlobStore({ factory, storage, budget = BLOB_CACHE_BUDGET_BYTES, now = Date.now }: BrowserBlobStoreOptions): BrowserBlobStore {
  let database: Promise<IDBDatabase> | undefined;
  let persistence: Promise<BlobPersistenceV1> | undefined;

  const open = (): Promise<IDBDatabase> =>
    (database ??= new Promise<IDBDatabase>((resolve, reject) => {
      if (!factory) return reject(new BlobStoreFault("storage.failed"));
      const opening = factory.open(BLOB_DATABASE_NAME, BLOB_DATABASE_VERSION);
      opening.onupgradeneeded = () => {
        opening.result.createObjectStore(PINNED_BLOB_STORE, { keyPath: "hash" }).createIndex(HOLDERS_INDEX, "holders", { multiEntry: true });
        opening.result.createObjectStore(CACHED_BLOB_STORE, { keyPath: "hash" }).createIndex(RECENCY_INDEX, ["lastAccessedAt", "size"]);
      };
      opening.onsuccess = () => {
        opening.result.onversionchange = () => {
          opening.result.close();
          database = undefined;
        };
        resolve(opening.result);
      };
      opening.onerror = () => reject(new BlobStoreFault("storage.failed", undefined, opening.error));
    }).catch(error => {
      database = undefined;
      throw error;
    }));

  async function transact<T>(stores: string[], mode: IDBTransactionMode, durability: IDBTransactionDurability, body: (transaction: IDBTransaction) => Promise<T>): Promise<T> {
    const transaction = (await open()).transaction(stores, mode, { durability });
    const settled = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
    });
    settled.catch(() => undefined);
    try {
      const value = await body(transaction);
      await settled;
      return value;
    } catch (error) {
      try {
        transaction.abort();
      } catch {}
      await settled.catch(() => undefined);
      throw error;
    }
  }

  /** ♻️ Deletes least recently used cache entries until at most `limit` bytes remain; returns the bytes found. */
  async function evict(transaction: IDBTransaction, limit: number): Promise<number> {
    const cache = transaction.objectStore(CACHED_BLOB_STORE), entries: { hash: IDBValidKey; size: number }[] = [];
    await walk(cache.index(RECENCY_INDEX).openKeyCursor(), cursor => entries.push({ hash: cursor.primaryKey, size: (cursor.key as number[])[1]! }));
    const found = entries.reduce((sum, entry) => sum + entry.size, 0);
    let total = found;
    for (const entry of entries) {
      if (total <= limit) break;
      total -= entry.size;
      await request(cache.delete(entry.hash));
    }
    return found;
  }

  /** 🧹️ Runs a write; when the quota is exhausted it gives up cache entries, never pinned ones, before refusing. */
  async function withRoom<T>(needed: number, write: () => Promise<T>): Promise<T> {
    const trim = (limit: (found: number) => number) =>
      transact([CACHED_BLOB_STORE], "readwrite", "relaxed", async transaction => {
        const found = await evict(transaction, Number.POSITIVE_INFINITY);
        await evict(transaction, Math.max(0, limit(found)));
        return found;
      });
    for (const limit of [(found: number) => found - needed, () => 0, undefined]) {
      try {
        return await write();
      } catch (error) {
        if (!quota(error)) throw error;
        if (!limit || (await trim(limit).catch(() => 0)) === 0) throw new BlobStoreFault("storage.full", undefined, error);
      }
    }
    throw new BlobStoreFault("storage.full");
  }

  const bytesOf = (records: readonly BlobRecordV1[]) => records.reduce((sum, record) => sum + record.size, 0);

  return {
    async pin(holder, blobs, options = {}) {
      persistence ??= requestPersistentStorage(storage);
      const records = await admit(blobs, options);
      await withRoom(bytesOf(records), () =>
        transact([PINNED_BLOB_STORE, CACHED_BLOB_STORE], "readwrite", "strict", async transaction => {
          const pinned = transaction.objectStore(PINNED_BLOB_STORE), cache = transaction.objectStore(CACHED_BLOB_STORE);
          const report = reporter("write", records.map(record => record.size), options);
          for (const record of records) {
            options.signal?.throwIfAborted();
            const existing = await request<PinnedBlobRecordV1 | undefined>(pinned.get(record.hash));
            await request(pinned.put({ ...record, holders: [...new Set([...(existing?.holders ?? []), holder])] }));
            await request(cache.delete(record.hash));
            report();
          }
          options.signal?.throwIfAborted();
        }),
      );
    },

    async hold(holder, hashes, options = {}) {
      return withRoom(0, () =>
        transact([PINNED_BLOB_STORE, CACHED_BLOB_STORE], "readwrite", "strict", async transaction => {
          const pinned = transaction.objectStore(PINNED_BLOB_STORE), cache = transaction.objectStore(CACHED_BLOB_STORE);
          const found: PinnedBlobRecordV1[] = [], missing: string[] = [];
          for (const hash of new Set(hashes)) {
            options.signal?.throwIfAborted();
            const held = await request<PinnedBlobRecordV1 | undefined>(pinned.get(hash));
            if (options.sourceHolder !== undefined && !held?.holders.includes(options.sourceHolder)) {
              missing.push(hash);
              continue;
            }
            const cached = held ? undefined : await request<CachedBlobRecordV1 | undefined>(cache.get(hash));
            if (held) found.push(unmarked(held));
            else if (cached) found.push({ hash, mediaType: cached.mediaType, encoding: cached.encoding, size: cached.size, bytes: cached.bytes, holders: [] });
            else missing.push(hash);
          }
          if (missing.length) return missing;
          const report = reporter("write", found.map(record => record.size), options);
          for (const record of found) {
            options.signal?.throwIfAborted();
            await request(pinned.put({ ...record, holders: [...new Set([...record.holders, holder])] }));
            await request(cache.delete(record.hash));
            report();
          }
          return missing;
        }),
      );
    },

    async acknowledge(holder, options = {}) {
      const held = await transact([PINNED_BLOB_STORE], "readonly", "default", transaction => request<string[]>(transaction.objectStore(PINNED_BLOB_STORE).index(HOLDERS_INDEX).getAllKeys(holder)));
      const report = reporter("write", held.map(() => 0), options);
      let released = 0, retained = 0;
      for (let at = 0; at < held.length; at += RELEASE_SLICE) {
        options.signal?.throwIfAborted();
        const part = held.slice(at, at + RELEASE_SLICE);
        try {
          await withRoom(0, () =>
            transact([PINNED_BLOB_STORE, CACHED_BLOB_STORE], "readwrite", "strict", async transaction => {
              const pinned = transaction.objectStore(PINNED_BLOB_STORE), cache = transaction.objectStore(CACHED_BLOB_STORE);
              for (const hash of part) {
                const record = await request<PinnedBlobRecordV1 | undefined>(pinned.get(hash));
                if (!record?.holders.includes(holder)) continue;
                const { holders, ...blob } = unmarked(record), rest = holders.filter(other => other !== holder);
                if (rest.length) await request(pinned.put({ ...blob, holders: rest }));
                else {
                  await request(cache.put({ ...blob, lastAccessedAt: now() }));
                  await request(pinned.delete(hash));
                }
              }
              await evict(transaction, budget);
            }),
          );
          released += part.length;
        } catch (error) {
          if (!(error instanceof BlobStoreFault) || error.code !== "storage.full") throw error;
          retained += part.length;
        }
        for (const _ of part) report();
      }
      return { released, retained };
    },

    async cache(blobs, options = {}) {
      const records = (await admit(blobs, options)).filter(record => record.size <= budget);
      await withRoom(bytesOf(records), () =>
        transact([PINNED_BLOB_STORE, CACHED_BLOB_STORE], "readwrite", "relaxed", async transaction => {
          const pinned = transaction.objectStore(PINNED_BLOB_STORE), cache = transaction.objectStore(CACHED_BLOB_STORE);
          const report = reporter("write", records.map(record => record.size), options);
          for (const record of records) {
            options.signal?.throwIfAborted();
            if (!(await request(pinned.get(record.hash)))) await request(cache.put({ ...record, lastAccessedAt: now() }));
            report();
          }
          await evict(transaction, budget);
        }),
      );
    },

    async get(hash) {
      const [held, cached] = await transact([PINNED_BLOB_STORE, CACHED_BLOB_STORE], "readonly", "default", async transaction => {
        const held = await request<PinnedBlobRecordV1 | undefined>(transaction.objectStore(PINNED_BLOB_STORE).get(hash));
        return [held, held ? undefined : await request<CachedBlobRecordV1 | undefined>(transaction.objectStore(CACHED_BLOB_STORE).get(hash))] as const;
      });
      const record = held ?? cached;
      if (!record) return undefined;
      let intact: BlobRecordV1 | undefined, damage: unknown;
      try {
        intact = verified({ hash, mediaType: record.mediaType, encoding: record.encoding, bytes: new Uint8Array(record.bytes) });
      } catch (error) {
        damage = error;
      }
      if (!intact && held) throw damage;
      if (cached) {
        await transact([CACHED_BLOB_STORE], "readwrite", "relaxed", async transaction => {
          const cache = transaction.objectStore(CACHED_BLOB_STORE);
          const current = await request<CachedBlobRecordV1 | undefined>(cache.get(hash));
          if (!current) return;
          await request(intact ? cache.put({ ...current, lastAccessedAt: now() }) : cache.delete(hash));
        }).catch(error => {
          if (!quota(error)) throw error;
        });
      }
      return intact && { hash, mediaType: intact.mediaType, encoding: intact.encoding, bytes: new Uint8Array(intact.bytes), pinned: held !== undefined };
    },

    async collect(live, { collectable, graceMs, signal }) {
      const pinnedHashes = await transact([PINNED_BLOB_STORE], "readonly", "default", async transaction => {
        const hashes = new Set<string>();
        await walk(transaction.objectStore(PINNED_BLOB_STORE).index(HOLDERS_INDEX).openKeyCursor(), cursor => hashes.add(cursor.primaryKey as string));
        return [...hashes];
      });
      const deleted: string[] = [];
      let marked = 0, deletedBytes = 0;
      for (let at = 0; at < pinnedHashes.length; at += COLLECT_SLICE) {
        signal?.throwIfAborted();
        await withRoom(0, () =>
          transact([PINNED_BLOB_STORE], "readwrite", "strict", async transaction => {
            const pinned = transaction.objectStore(PINNED_BLOB_STORE);
            for (const hash of pinnedHashes.slice(at, at + COLLECT_SLICE)) {
              const record = await request<PinnedBlobRecordV1 | undefined>(pinned.get(hash));
              if (!record) continue;
              if (live.has(hash) || !record.holders.every(collectable)) {
                if (record.unreferencedAt !== undefined) await request(pinned.put(unmarked(record)));
              } else if (record.unreferencedAt === undefined) {
                await request(pinned.put({ ...record, unreferencedAt: now() }));
                marked++;
              } else if (now() - record.unreferencedAt >= graceMs) {
                await request(pinned.delete(hash));
                deleted.push(hash);
                deletedBytes += record.size;
              }
            }
          }),
        );
        await slice();
      }
      return { marked, deleted, deletedBytes };
    },

    holders() {
      return transact([PINNED_BLOB_STORE], "readonly", "default", async transaction => {
        const names: string[] = [];
        await walk(transaction.objectStore(PINNED_BLOB_STORE).index(HOLDERS_INDEX).openKeyCursor(null, "nextunique"), cursor => names.push(cursor.key as string));
        return names;
      });
    },
  };
}
