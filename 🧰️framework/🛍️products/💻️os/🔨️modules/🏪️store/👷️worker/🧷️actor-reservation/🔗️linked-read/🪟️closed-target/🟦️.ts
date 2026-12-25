/** 🪟️ Serves linked reads of artifacts nobody has open through shared, read-only, revision-pinned actors. */
import policy from "./🔣️.json" with { type: "json" };

export type LinkedTargetDialect = Readonly<{ artifactKind: string; standard: string; subset: string }>;
export type LinkedTargetKey = Readonly<{ spaceId: string; artifactId: string }>;
export type LinkedReadControl = Readonly<{ signal: AbortSignal; progress(completed: bigint): void }>;
export type LinkedReadActor = Readonly<{
  read(checkpointId: string | null, control: LinkedReadControl): Promise<Uint8Array>;
  close(): void | Promise<void>;
}>;
export type PersistedTargetHead =
  | Readonly<{ state: "present"; dialect: LinkedTargetDialect; revision: string; open(signal: AbortSignal): Promise<LinkedReadActor> }>
  | Readonly<{ state: "deleted" }>
  | Readonly<{ state: "absent" }>;
export type LinkedTargetStore = Readonly<{ head(key: LinkedTargetKey, signal: AbortSignal): Promise<PersistedTargetHead> }>;
export type ClosedTargetRequest = LinkedTargetKey & Readonly<{ dialect: LinkedTargetDialect; checkpointId: string | null }>;

type Entry = {
  readonly abort: AbortController;
  readonly actor: Promise<LinkedReadActor>;
  readonly reads: Map<string | null, Promise<Uint8Array>>;
  readonly listeners: Set<LinkedReadControl>;
  tail: Promise<unknown>;
  readers: number;
};

/** 🗣️ Resolves one refusal code in the reader's language; no language is assumed. */
export function linkedReadRefusalText(code: string, language: "en" | "de"): string | undefined {
  return (policy.refusals as Record<string, Readonly<Record<"en" | "de", string>>>)[code]?.[language];
}

function cancellable<T>(work: Promise<T>, signal: AbortSignal): Promise<T> {
  return new Promise((resolve, reject) => {
    const abort = () => reject(Error("link-read.cancelled"));
    if (signal.aborted) return abort();
    signal.addEventListener("abort", abort, { once: true });
    work.then(resolve, reject).finally(() => signal.removeEventListener("abort", abort));
  });
}

/** 👥️ One actor per target revision: readers of the same revision share it and the last one closes it. */
export class ClosedTargetReads {
  private readonly entries = new Map<string, Entry>();
  private readonly store: LinkedTargetStore;
  private readonly capacity: number;
  constructor(store: LinkedTargetStore, capacity: number = policy.maximumActors) {
    this.store = store;
    this.capacity = capacity;
  }

  async read(request: ClosedTargetRequest, control: LinkedReadControl): Promise<Uint8Array> {
    const { spaceId, artifactId, dialect, checkpointId } = request;
    const head = await cancellable(this.store.head({ spaceId, artifactId }, control.signal), control.signal);
    if (control.signal.aborted) throw Error("link-read.cancelled");
    if (head.state === "deleted") throw Error("link-read.target-deleted");
    if (head.state === "absent") throw Error("link-read.target-unavailable");
    if (head.dialect.artifactKind !== dialect.artifactKind || head.dialect.standard !== dialect.standard || head.dialect.subset !== dialect.subset) throw Error("link-read.target-dialect");
    const key = JSON.stringify([spaceId, artifactId, head.revision]);
    let entry = this.entries.get(key);
    if (!entry) {
      if (this.entries.size >= this.capacity) throw Error("link-read.capacity");
      const abort = new AbortController();
      entry = { abort, actor: head.open(abort.signal), reads: new Map(), listeners: new Set(), tail: Promise.resolve(), readers: 0 };
      this.entries.set(key, entry);
    }
    entry.readers++;
    entry.listeners.add(control);
    try {
      const bytes = await cancellable(this.shared(entry, checkpointId), control.signal);
      return bytes.slice();
    } finally {
      entry.listeners.delete(control);
      if (--entry.readers === 0) this.retire(key, entry);
    }
  }

  private shared(entry: Entry, checkpointId: string | null): Promise<Uint8Array> {
    let read = entry.reads.get(checkpointId);
    if (read) return read;
    const progress = (completed: bigint) => entry.listeners.forEach((listener) => listener.progress(completed));
    read = entry.tail.then(async () => {
      const actor = await entry.actor;
      if (entry.abort.signal.aborted) throw Error("link-read.cancelled");
      return actor.read(checkpointId, { signal: entry.abort.signal, progress });
    });
    entry.tail = read.catch(() => {});
    entry.reads.set(checkpointId, read);
    return read;
  }

  private retire(key: string, entry: Entry): void {
    if (this.entries.get(key) === entry) this.entries.delete(key);
    entry.abort.abort();
    for (const read of entry.reads.values()) void read.then((bytes) => bytes.fill(0), () => {});
    void entry.actor.then((actor) => actor.close()).catch(() => {});
  }
}

let mounted: ClosedTargetReads | null = null;

/** 🔌️ The host installs its persisted-head store once per worker, so every requester shares one pool. */
export function mountLinkedTargetStore(store: LinkedTargetStore | null): void {
  mounted = store === null ? null : new ClosedTargetReads(store);
}

/** 📖️ Reads a closed target through the worker's pool, or refuses when the host has no store. */
export function readClosedTarget(request: ClosedTargetRequest, control: LinkedReadControl): Promise<Uint8Array> {
  return mounted ? mounted.read(request, control) : Promise.reject(Error("link-read.target-unavailable"));
}
