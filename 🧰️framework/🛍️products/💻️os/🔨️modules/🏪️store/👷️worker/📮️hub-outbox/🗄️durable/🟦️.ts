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
const PIN_SCAN_LIMIT = 32;
const PIN_PREFIX = "semio-outbox-pin:";
const PIN_HOLDER = /^semio-outbox-pin:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/u;

export type DurableScope = Readonly<{ user: string; document: string }>;
export type UnreplayedScope = DurableScope & Readonly<{ writer: string; through: number }>;
export type DurableEdit = Readonly<{ id: string; dependencies: readonly string[]; payload: unknown; blobs?: readonly BlobInputV1[] }>;
type DraftBacking = { readonly id: string; sequence?: number; pinHolder?: string; releasePin?: string };
type PendingDraft = Readonly<{ edit: DurableEdit; backing: DraftBacking }>;
type PinJournal = { sequence: string } & (
  { phase: "pending"; producer: string | null } |
  { phase: "live"; entry: number } |
  { phase: "release" }
);

export type DurableRecord = { sequence?: number; user: string; document: string; writer: string; id: string; dependencies: string[]; payload: unknown; pinned: boolean; pinHolder?: string };
export type DurableState = Readonly<{ unstored: number; fault?: "storage.full" | "storage.failed" }>;
/** 🛡️ Foreign drafts remain stored when their writer's lifetime cannot be verified. */
export class DraftRecoveryDeferredV1 extends Error {
  constructor() {
    super("writer locks are unavailable for draft recovery");
  }
}

export type DurableWriter = Readonly<{
  writer: string;
  append(edits: readonly DurableEdit[]): void;
  remove(ids: readonly string[]): void;
  adopt(): Promise<DurableRecord[]>;
  settled(): Promise<void>;
  close(): Promise<void>;
}>;
export type DurableOutboxOptions = Readonly<{ factory: IDBFactory; locks?: Pick<LockManager, "request" | "query">; blobs?: BrowserBlobStore }>;

/** 📍️ Locates a persisted pin without deriving a current holder from a reused operation ID. */
function recordPinHolder(record: DurableRecord): string | undefined {
  if (!record.pinned) return undefined;
  if (record.pinHolder === undefined) return `${record.user}/${record.document}/${record.id}`;
  if (!PIN_HOLDER.test(record.pinHolder)) throw new Error("invalid stored draft pin holder");
  return record.pinHolder;
}

const request = <T>(pending: IDBRequest): Promise<T> =>
  new Promise((resolve, reject) => {
    pending.onsuccess = () => resolve(pending.result as T);
    pending.onerror = () => reject(pending.error);
  });

/** 🧭️ Write order, except that an entry never precedes one it depends on. */
export function replayOrder<T extends Readonly<{ id: string; dependencies: readonly string[] }>>(entries: readonly T[]): T[] {
  const byId = new Map(entries.map(entry => [entry.id, entry]));
  const seen = new Set<string>(), ordered = new Set<T>();
  for (const entry of entries) {
    if (ordered.has(entry)) continue;
    const stack = [{ entry, next: 0 }];
    seen.add(entry.id);
    while (stack.length) {
      const current = stack.at(-1)!;
      if (current.next === current.entry.dependencies.length) {
        ordered.add(current.entry);
        stack.pop();
        continue;
      }
      const dependency = byId.get(current.entry.dependencies[current.next++]!);
      if (dependency && !seen.has(dependency.id)) {
        seen.add(dependency.id);
        stack.push({ entry: dependency, next: 0 });
      }
    }
  }
  return [...ordered];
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

  async function queuePinRelease(store: IDBObjectStore, holder: string): Promise<void> {
    if (PIN_HOLDER.test(holder)) await request(store.put({ sequence: holder, phase: "release" } satisfies PinJournal));
  }

  async function finishPinRelease(holder: string, signal?: AbortSignal): Promise<void> {
    if (!blobs) return;
    const result = await blobs.acknowledge(holder, { signal });
    if (result && result.retained > 0) throw Object.assign(new Error("draft pin release needs storage room"), { code: "storage.full" });
    if (PIN_HOLDER.test(holder)) await transact("readwrite", async store => {
      const journal = await request<PinJournal | undefined>(store.get(holder));
      if (journal?.phase === "release") await request(store.delete(holder));
    });
  }

  async function pinJournalPage(before: string): Promise<string[]> {
    return transact("readonly", store => new Promise((resolve, reject) => {
      const holders: string[] = [];
      const scan = store.openKeyCursor(null, "prev");
      scan.onerror = () => reject(scan.error);
      scan.onsuccess = () => {
        const cursor = scan.result, key = cursor?.key;
        if (!cursor || typeof key !== "string" || key <= PIN_PREFIX) return resolve(holders);
        if (key > before) return cursor.continue(before);
        if (key < before && PIN_HOLDER.test(key)) holders.push(key);
        if (holders.length === PIN_SCAN_LIMIT) return resolve(holders);
        cursor.continue();
      };
    }));
  }

  async function recoverPin(holder: string, signal?: AbortSignal): Promise<void> {
    const journal = await transact("readonly", store => request<PinJournal | undefined>(store.get(holder)));
    if (!journal || journal.phase === "live") return;
    if (journal.phase === "pending") {
      if (!locks || !journal.producer) return;
      const claimed = await locks.request(LOCK_PREFIX + journal.producer, { mode: "exclusive", ifAvailable: true }, lock => {
        signal?.throwIfAborted();
        if (!lock) return false;
        return transact("readwrite", async store => {
          const current = await request<PinJournal | undefined>(store.get(holder));
          if (current?.phase !== "pending" || current.producer !== journal.producer) return false;
          await queuePinRelease(store, holder);
          return true;
        });
      });
      if (!claimed) return;
    }
    await finishPinRelease(holder, signal);
  }

  /** 🧹️ Retires abandoned generation pins in bounded pages while preserving live producer and draft custody. */
  async function recoverPins(signal?: AbortSignal): Promise<void> {
    if (!blobs) return;
    let before = PIN_PREFIX + "g";
    let fault: unknown;
    for (;;) {
      signal?.throwIfAborted();
      const holders = await pinJournalPage(before);
      for (const holder of holders) {
        signal?.throwIfAborted();
        try { await recoverPin(holder, signal); }
        catch (error) { fault ??= error; }
      }
      if (holders.length < PIN_SCAN_LIMIT) break;
      before = holders.at(-1)!;
    }
    if (fault) throw fault;
  }

  function writer(scope: DurableScope, onState: (state: DurableState) => void = () => {}): DurableWriter {
    const id = crypto.randomUUID();
    const additions = new Map<string, PendingDraft>();
    const owned = new Map<string, DraftBacking>();
    const removals = new Set<DraftBacking>();
    const key = (edit: string) => [scope.user, scope.document, edit];
    let release = (): void => {};
    let writerLock: Promise<void> | undefined;
    const locked = new Promise<void>((granted, denied) => {
      if (!locks) return granted();
      const request = locks.request(LOCK_PREFIX + id, () => new Promise<void>(resolve => {
        release = resolve;
        granted();
      })).then(() => undefined);
      writerLock = request;
      void request.catch(denied);
    });
    void locked.catch(() => undefined);
    let closing: Promise<void> | undefined;
    const adoptions = new Set<Promise<DurableRecord[]>>();
    const assertOpen = () => {
      if (closing) throw new Error("closed draft writer");
    };
    let running: Promise<void> | undefined, retry: ReturnType<typeof setTimeout> | undefined, failures = 0, failed = false;

    async function write(): Promise<void> {
      await locked;
      const gone = [...removals];
      if (gone.length) {
        const released = await transact("readwrite", async store => {
          const pinned: { backing: DraftBacking; holder: string }[] = [];
          for (const backing of gone) {
            if (backing.releasePin) continue;
            if (backing.sequence === undefined) {
              if (backing.pinHolder) {
                await queuePinRelease(store, backing.pinHolder);
                pinned.push({ backing, holder: backing.pinHolder });
              }
              continue;
            }
            const found = await request<DurableRecord | undefined>(store.get(backing.sequence));
            if (!found || found.writer !== id || found.id !== backing.id || found.user !== scope.user || found.document !== scope.document) continue;
            const holder = recordPinHolder(found);
            await request(store.delete(backing.sequence));
            if (holder) {
              await queuePinRelease(store, holder);
              pinned.push({ backing, holder });
            }
          }
          return pinned;
        });
        for (const { backing, holder } of released) backing.releasePin = holder;
        for (const backing of gone) {
          if (backing.releasePin) await finishPinRelease(backing.releasePin);
          removals.delete(backing);
        }
      }
      const added = [...additions.values()];
      if (!added.length) return;
      const pendingPins = added.filter(({ edit, backing }) => edit.blobs?.length && backing.sequence === undefined);
      if (pendingPins.length) {
        if (!blobs) throw new Error("draft blob storage is unavailable");
        await transact("readwrite", async store => {
          for (const { backing } of pendingPins) {
            const holder = backing.pinHolder ??= PIN_PREFIX + crypto.randomUUID();
            const producer = locks ? id : null;
            const current = await request<PinJournal | undefined>(store.get(holder));
            if (!current) await request(store.add({ sequence: holder, phase: "pending", producer } satisfies PinJournal));
            else if (current.phase !== "pending" || current.producer !== producer) throw new Error("draft pin reservation is no longer pending");
          }
        });
        for (const { edit, backing } of pendingPins) await blobs.pin(backing.pinHolder!, edit.blobs!);
      }
      const inserted = await transact("readwrite", async store => {
        const rows: { backing: DraftBacking; sequence: number }[] = [];
        for (const { edit, backing } of added) {
          if (await request(store.index("entry").getKey(key(edit.id)))) continue;
          const pinHolder = backing.pinHolder;
          if (edit.blobs?.length && (!pinHolder || backing.sequence !== undefined)) throw new Error("draft pin ownership changed before insertion");
          const sequence = await request(store.add({
            ...scope, writer: id, id: edit.id, dependencies: [...edit.dependencies], payload: edit.payload,
            pinned: pinHolder !== undefined, ...(pinHolder === undefined ? {} : { pinHolder }),
          } satisfies DurableRecord));
          if (typeof sequence !== "number") throw new Error("invalid stored draft sequence");
          if (pinHolder) await request(store.put({ sequence: pinHolder, phase: "live", entry: sequence } satisfies PinJournal));
          rows.push({ backing, sequence });
        }
        return rows;
      });
      for (const { backing, sequence } of inserted) backing.sequence = sequence;
      for (const pending of added) {
        const { edit, backing } = pending;
        const current = additions.get(edit.id);
        if (current === pending) additions.delete(edit.id);
        if (backing.sequence !== undefined) continue;
        if (owned.get(edit.id) === backing) owned.delete(edit.id);
        if (backing.pinHolder) removals.add(backing);
      }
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
        if (!failed && (additions.size || removals.size)) void drain();
      }));
    }

    const schedule = () => {
      clearTimeout(retry);
      void drain();
    };

    async function adoptObserved(): Promise<DurableRecord[]> {
      await locked;
      const records = await transact("readonly", store => request<DurableRecord[]>(store.index("scope").getAll([scope.user, scope.document])));
      const observed = records.filter(record => record.writer !== id && record.sequence !== undefined);
      if (observed.length === 0) return [];
      const recoveryLocks = locks;
      if (!recoveryLocks) throw new DraftRecoveryDeferredV1();

      const available = new Set<string>();
      const writers = [...new Set(observed.map(record => record.writer))].sort();
      const claim = () => transact("readwrite", async store => {
        const selected = new Map(observed.filter(record => available.has(record.writer)).map(record => [record.sequence!, record]));
        const current = await request<DurableRecord[]>(store.index("scope").getAll([scope.user, scope.document]));
        const claimed: DurableRecord[] = [];
        for (const record of current) {
          const previous = record.sequence === undefined ? undefined : selected.get(record.sequence);
          if (!previous || record.writer !== previous.writer || record.id !== previous.id) continue;
          const adopted = { ...record, writer: id };
          await request(store.put(adopted));
          claimed.push(adopted);
        }
        return replayOrder(claimed.sort((left, right) => left.sequence! - right.sequence!));
      });
      const claimWithLocks = async (index: number): Promise<DurableRecord[]> => {
        const writer = writers[index];
        if (writer === undefined) return available.size === 0 ? Promise.resolve([]) : claim();
        return await recoveryLocks.request(LOCK_PREFIX + writer, { mode: "exclusive", ifAvailable: true }, lock => {
          if (lock) available.add(writer);
          return claimWithLocks(index + 1);
        });
      };
      return claimWithLocks(0);
    }

    return {
      writer: id,
      append(edits) {
        assertOpen();
        for (const edit of edits) {
          if (owned.has(edit.id)) continue;
          const backing: DraftBacking = { id: edit.id };
          owned.set(edit.id, backing);
          additions.set(edit.id, { edit, backing });
        }
        schedule();
      },
      remove(ids) {
        assertOpen();
        for (const edit of ids) {
          const backing = owned.get(edit);
          if (!backing) continue;
          owned.delete(edit);
          additions.delete(edit);
          removals.add(backing);
        }
        if (removals.size) schedule();
      },
      async adopt() {
        assertOpen();
        const operation = adoptObserved();
        adoptions.add(operation);
        try {
          const rows = await operation;
          for (const row of rows) owned.set(row.id, { id: row.id, sequence: row.sequence! });
          return rows;
        } finally {
          adoptions.delete(operation);
        }
      },
      async settled() {
        while (running) await running;
      },
      close() {
        return closing ??= (async () => {
          await Promise.allSettled(adoptions);
          while (running) await running;
          clearTimeout(retry);
          await locked.catch(() => undefined);
          release();
          await writerLock?.catch(() => undefined);
        })();
      },
    };
  }

  /** 🚮️ Removes everything a user left unacknowledged, for sign-out; answers how many edits were discarded. */
  async function clear(user: string): Promise<number> {
    const count = await transact("readwrite", async store => {
      const rows = await request<DurableRecord[]>(store.index("user").getAll(user));
      for (const row of rows) {
        const holder = row.pinHolder ? recordPinHolder(row) : undefined;
        if (holder) await queuePinRelease(store, holder);
        await request(store.delete(row.sequence!));
      }
      return rows.length;
    });
    void recoverPins().catch(() => undefined);
    return count;
  }

  /** 🧮️ How many edits of `user` still await acknowledgement, over every document and tab. */
  async function count(user: string): Promise<number> {
    return transact("readonly", async store => (await request<IDBValidKey[]>(store.index("user").getAllKeys(user))).length);
  }

  /** 🧹️ Drops only the recorded prefix of unreplayable drafts for the specified writer. */
  async function discard(scope: UnreplayedScope): Promise<void> {
    if (typeof scope.writer !== "string" || scope.writer.length === 0 || !Number.isSafeInteger(scope.through) || scope.through < 1) {
      throw new Error("unreplayed draft selection requires a writer and a bounded prefix");
    }
    const released = await transact("readwrite", async store => {
      const pinned: string[] = [];
      const rows = await request<DurableRecord[]>(store.index("scope").getAll([scope.user, scope.document]));
      for (const row of rows) {
        if (scope.writer !== row.writer || row.sequence === undefined || row.sequence > scope.through) continue;
        const holder = recordPinHolder(row);
        await request(store.delete(row.sequence!));
        if (holder) {
          await queuePinRelease(store, holder);
          pinned.push(holder);
        }
      }
      return pinned;
    });
    for (const holder of released) await finishPinRelease(holder).catch(error => {
      if (!PIN_HOLDER.test(holder)) throw error;
    });
  }

  return { writer, clear, count, discard, recoverPins };
}
