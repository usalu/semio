/** 🗄️ Atomic, bounded archive event journals. */
import type { ArchiveEvent, ArchiveState } from "../🟦️.ts";

/** 📏️ Number of recent events retained after their effects enter the checkpoint. */
export const JOURNAL_LIMIT = 128;
/** 📖️ A committed archive checkpoint. */
export type JournalHead = { readonly revision: number; readonly state: ArchiveState };
/** 🧰️ A journal serializes each event with its resulting checkpoint. */
export interface ArchiveJournal {
  read(seed: ArchiveState): JournalHead | Promise<JournalHead>;
  commit(seed: ArchiveState, event: ArchiveEvent): JournalHead | Promise<JournalHead>;
}

type Fold = (state: ArchiveState, event: ArchiveEvent) => ArchiveState;

/** 🧠️ A synchronous journal for injected memory storage. */
export function memoryJournal(fold: Fold): ArchiveJournal & { readonly history: readonly { readonly revision: number; readonly event: ArchiveEvent }[] } {
  let head: JournalHead | undefined;
  const history: { revision: number; event: ArchiveEvent }[] = [];
  return {
    get history() { return history; },
    read: (seed) => (head ??= { revision: 0, state: seed }),
    commit: (seed, event) => { const previous = head ?? { revision: 0, state: seed }; head = { revision: previous.revision + 1, state: fold(previous.state, event) }; history.push({ revision: head.revision, event }); if (history.length > JOURNAL_LIMIT) history.shift(); return head; },
  };
}

/** 💾️ IndexedDB serializes appends, checkpoints and truncation in one read-write transaction. */
export class IndexedJournal implements ArchiveJournal {
  #connection: Promise<IDBDatabase> | undefined;
  readonly #fold: Fold;
  readonly #name: string;
  constructor(name: string, fold: Fold) { this.#name = name; this.#fold = fold; }

  #open(): Promise<IDBDatabase> {
    if (this.#connection !== undefined) return this.#connection;
    const pending = new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open(this.#name, 1);
      request.onupgradeneeded = () => { const db = request.result; if (!db.objectStoreNames.contains("head")) db.createObjectStore("head"); if (!db.objectStoreNames.contains("events")) db.createObjectStore("events"); };
      request.onerror = () => reject(request.error ?? new Error("IndexedDB open failed"));
      request.onblocked = () => reject(new Error("IndexedDB open blocked"));
      request.onsuccess = () => { const db = request.result; db.onversionchange = () => { db.close(); this.#connection = undefined; }; resolve(db); };
    });
    this.#connection = pending.catch((error) => { this.#connection = undefined; throw error; });
    return this.#connection;
  }

  async #run(seed: ArchiveState, event?: ArchiveEvent): Promise<JournalHead> {
    const db = await this.#open();
    return new Promise<JournalHead>((resolve, reject) => {
      const tx = db.transaction(["head", "events"], "readwrite");
      const heads = tx.objectStore("head"), events = tx.objectStore("events");
      const request = heads.get("current");
      let result: JournalHead | undefined;
      request.onsuccess = () => {
        try {
          const stored = request.result as JournalHead | undefined;
          if (stored !== undefined && (!Number.isSafeInteger(stored.revision) || stored.revision < 0 || typeof stored.state !== "object" || stored.state === null)) throw new Error("Invalid journal checkpoint");
          const previous = stored ?? { revision: 0, state: seed };
          result = event === undefined ? previous : { revision: previous.revision + 1, state: this.#fold(previous.state, event) };
          if (request.result === undefined || event !== undefined) heads.put(result, "current");
          if (event !== undefined) {
            events.put({ revision: result.revision, event }, result.revision);
            if (result.revision > JOURNAL_LIMIT) events.delete(IDBKeyRange.upperBound(result.revision - JOURNAL_LIMIT));
          }
        } catch { tx.abort(); }
      };
      tx.oncomplete = () => result === undefined ? reject(new Error("IndexedDB returned no checkpoint")) : resolve(result);
      tx.onabort = () => reject(tx.error ?? new Error("IndexedDB transaction aborted"));
      tx.onerror = () => undefined;
    });
  }

  read(seed: ArchiveState): Promise<JournalHead> { return this.#run(seed); }
  commit(seed: ArchiveState, event: ArchiveEvent): Promise<JournalHead> { return this.#run(seed, event); }
}
