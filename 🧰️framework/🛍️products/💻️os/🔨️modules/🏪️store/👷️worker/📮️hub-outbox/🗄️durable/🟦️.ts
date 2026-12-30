/** 📮️ The outbox on disk (`🧬️schema/🔣️.json`): every edit the hub or folder has not acknowledged, per user and document, in
 * IndexedDB with strict durability. Each open document is one writer holding a Web Lock named after it; a writer whose lock is
 * gone (closed document, reloaded or crashed tab) is dead, and the next writer of the same document claims its entries. A
 * repeat send is possible by design and is harmless because the receiver recognises operation ids. Blobs an entry names are
 * pinned before the entry is written and released after it is removed.
 * @see https://w3c.github.io/web-locks/ */
import type { BlobInputV1, BrowserBlobStore } from "../../🧱️blob-cache/🗄️store/🟦️.ts";

export const OUTBOX_DATABASE_NAME = "semio-outbox";
export const OUTBOX_STORE = "entries";
const DATABASE_VERSION = 1;
const LOCK_PREFIX = "semio-outbox-writer:";
const RETRY_BASE_MS = 500;
const RETRY_MAXIMUM_MS = 30_000;

export type DurableScope = Readonly<{ user: string; document: string }>;
export type UnreplayedScope = DurableScope & Readonly<{ writer: string; through: number }>;
export type DurableEdit = Readonly<{ id: string; dependencies: readonly string[]; payload: unknown; blobs?: readonly BlobInputV1[] }>;
export type DurableRecord = { sequence?: number; user: string; document: string; writer: string; id: string; dependencies: string[]; payload: unknown; pinned: boolean };
export type DurableState = Readonly<{ unstored: number; fault?: "storage.full" | "storage.failed" }>;
export type DurableWriter = Readonly<{
  writer: string;
  append(edits: readonly DurableEdit[]): void;
  remove(ids: readonly string[]): void;
  adopt(): Promise<DurableRecord[]>;
  settled(): Promise<void>;
  close(): Promise<void>;
}>;
export type DurableOutboxOptions = Readonly<{ factory: IDBFactory; locks?: Pick<LockManager, "request" | "query">; blobs?: BrowserBlobStore }>;

const request = <T>(pending: IDBRequest): Promise<T> =>
  new Promise((resolve, reject) => {
    pending.onsuccess = () => resolve(pending.result as T);
    pending.onerror = () => reject(pending.error);
  });

/** 🧭️ Write order, except that an entry never precedes one it depends on. */
export function replayOrder<T extends Readonly<{ id: string; dependencies: readonly string[] }>>(entries: readonly T[]): T[] {
  const byId = new Map(entries.map(entry => [entry.id, entry])), seen = new Set<string>(), ordered: T[] = [];
  for (const entry of entries) {
    const stack = [entry];
    while (stack.length) {
      const next = stack.at(-1)!;
      seen.add(next.id);
      const missing = next.dependencies.map(id => byId.get(id)).find(dependency => dependency !== undefined && !seen.has(dependency.id));
      if (missing) stack.push(missing);
      else if (stack.pop() && !ordered.includes(next)) ordered.push(next);
    }
  }
  return ordered;
}

export function durableOutbox({ factory, locks, blobs }: DurableOutboxOptions) {
  let database: Promise<IDBDatabase> | undefined;
  const open = (): Promise<IDBDatabase> =>
    (database ??= new Promise<IDBDatabase>((resolve, reject) => {
      const opening = factory.open(OUTBOX_DATABASE_NAME, DATABASE_VERSION);
      opening.onupgradeneeded = () => {
        const store = opening.result.createObjectStore(OUTBOX_STORE, { keyPath: "sequence", autoIncrement: true });
        store.createIndex("entry", ["user", "document", "id"]);
        store.createIndex("scope", ["user", "document"]);
        store.createIndex("user", "user");
      };
      opening.onsuccess = () => {
        opening.result.onversionchange = () => {
          opening.result.close();
          database = undefined;
        };
        resolve(opening.result);
      };
      opening.onerror = () => reject(opening.error);
    }).catch(error => {
      database = undefined;
      throw error;
    }));

  async function transact<T>(mode: IDBTransactionMode, body: (store: IDBObjectStore) => Promise<T>): Promise<T> {
    const transaction = (await open()).transaction([OUTBOX_STORE], mode, { durability: mode === "readwrite" ? "strict" : "default" });
    const done = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
    });
    done.catch(() => undefined);
    try {
      const value = await body(transaction.objectStore(OUTBOX_STORE));
      await done;
      return value;
    } catch (error) {
      try {
        transaction.abort();
      } catch {}
      await done.catch(() => undefined);
      throw error;
    }
  }

  function writer(scope: DurableScope, onState: (state: DurableState) => void = () => {}): DurableWriter {
    const id = crypto.randomUUID(), additions = new Map<string, DurableEdit>(), removals = new Set<string>();
    const holder = (edit: string) => `${scope.user}/${scope.document}/${edit}`;
    const key = (edit: string) => [scope.user, scope.document, edit];
    let release = (): void => {};
    const locked = new Promise<void>(granted => {
      if (!locks) return granted();
      void locks.request(LOCK_PREFIX + id, () => new Promise<void>(resolve => {
        release = resolve;
        granted();
      }));
    });
    let running: Promise<void> | undefined, retry: ReturnType<typeof setTimeout> | undefined, failures = 0, failed = false;

    async function write(): Promise<void> {
      await locked;
      const gone = [...removals];
      if (gone.length) {
        const released = await transact("readwrite", async store => {
          const pinned: string[] = [];
          for (const edit of gone) {
            const found = await request<DurableRecord | undefined>(store.index("entry").get(key(edit)));
            if (!found) continue;
            if (found.pinned) pinned.push(edit);
            await request(store.delete(found.sequence!));
          }
          return pinned;
        });
        for (const edit of gone) removals.delete(edit);
        for (const edit of released) await blobs?.acknowledge(holder(edit));
      }
      const added = [...additions.values()];
      if (!added.length) return;
      for (const edit of added) if (edit.blobs?.length) await blobs!.pin(holder(edit.id), edit.blobs);
      await transact("readwrite", async store => {
        for (const edit of added) {
          if (await request(store.index("entry").getKey(key(edit.id)))) continue;
          await request(store.add({ ...scope, writer: id, id: edit.id, dependencies: [...edit.dependencies], payload: edit.payload, pinned: (edit.blobs?.length ?? 0) > 0 } satisfies DurableRecord));
        }
      });
      for (const edit of added) if (additions.get(edit.id) === edit) additions.delete(edit.id);
    }

    function drain(): Promise<void> {
      return (running ??= (async () => {
        await Promise.resolve();
        try {
          while (additions.size || removals.size) await write();
          failures = 0;
          if (failed) onState({ unstored: 0 });
          failed = false;
        } catch (error) {
          failed = true;
          const full = (error as { name?: string; code?: unknown }).name === "QuotaExceededError" || (error as { code?: unknown }).code === "storage.full";
          onState({ unstored: additions.size, fault: full ? "storage.full" : "storage.failed" });
          retry = setTimeout(() => void drain(), Math.min(RETRY_BASE_MS * 2 ** failures++, RETRY_MAXIMUM_MS));
        }
      })().finally(() => {
        running = undefined;
      }));
    }

    const schedule = () => {
      clearTimeout(retry);
      void drain();
    };

    return {
      writer: id,
      append(edits) {
        for (const edit of edits) {
          removals.delete(edit.id);
          additions.set(edit.id, edit);
        }
        schedule();
      },
      remove(ids) {
        for (const edit of ids) {
          additions.delete(edit);
          removals.add(edit);
        }
        if (ids.length) schedule();
      },
      async adopt() {
        await locked;
        const all = () => transact("readonly", store => request<DurableRecord[]>(store.index("scope").getAll([scope.user, scope.document])));
        const found = await all();
        const alive = new Set(((await locks?.query())?.held ?? []).map(lock => lock.name));
        const dead = new Set(found.map(record => record.writer).filter(other => other !== id && !alive.has(LOCK_PREFIX + other)));
        if (!dead.size) return [];
        const claimed = await transact("readwrite", async store => {
          const claimed: DurableRecord[] = [];
          for (const record of await request<DurableRecord[]>(store.index("scope").getAll([scope.user, scope.document]))) {
            if (!dead.has(record.writer)) continue;
            await request(store.put({ ...record, writer: id }));
            claimed.push({ ...record, writer: id });
          }
          return claimed;
        });
        return replayOrder(claimed.sort((left, right) => left.sequence! - right.sequence!));
      },
      async settled() {
        while (running) await running;
      },
      async close() {
        while (running) await running;
        clearTimeout(retry);
        release();
      },
    };
  }

  /** 🚮️ Removes everything a user left unacknowledged, for sign-out; answers how many edits were discarded. */
  async function clear(user: string): Promise<number> {
    return transact("readwrite", async store => {
      const keys = await request<IDBValidKey[]>(store.index("user").getAllKeys(user));
      for (const key of keys) await request(store.delete(key));
      return keys.length;
    });
  }

  /** 🧮️ How many edits of `user` still await acknowledgement, over every document and tab. */
  async function count(user: string): Promise<number> {
    return transact("readonly", async store => (await request<IDBValidKey[]>(store.index("user").getAllKeys(user))).length);
  }

  /** 🧹️ Drops the specified scope, optionally restricted to the writer that claimed an unreplayable edit. */
  async function discard(scope: DurableScope | UnreplayedScope): Promise<void> {
    const released = await transact("readwrite", async store => {
      const pinned: string[] = [];
      const rows = await request<DurableRecord[]>(store.index("scope").getAll([scope.user, scope.document]));
      for (const row of rows) {
        if ("writer" in scope && (scope.writer !== row.writer || row.sequence === undefined || row.sequence > scope.through)) continue;
        await request(store.delete(row.sequence!));
        if (row.pinned) pinned.push(row.id);
      }
      return pinned;
    });
    for (const id of released) await blobs?.acknowledge(`${scope.user}/${scope.document}/${id}`);
  }

  return { writer, clear, count, discard };
}
