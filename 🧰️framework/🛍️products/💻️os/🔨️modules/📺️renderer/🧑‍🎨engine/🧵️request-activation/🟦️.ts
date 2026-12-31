/** 🪪️ Shares one pending actor activation among individually cancellable request claimants. */
export class SharedRequestActivation<T, A = undefined> {
  private current: { promise: Promise<T>; pending: boolean; cancelled: boolean; restart: boolean; mode: "normal" | "deferred"; waiters: Set<symbol> } | undefined;
  private closed = false;
  private readonly retirement = new AbortController();
  private normalWaiters = 0;
  private readonly start: (argument: A, mode: "normal" | "deferred") => Promise<T>;
  private readonly cancel: () => void;

  constructor(start: (argument: A, mode: "normal" | "deferred") => Promise<T>, cancel: () => void) {
    this.start = start;
    this.cancel = cancel;
  }

  /** 📥️ Joins one activation; a normal claimant supersedes only a still-pending deferred generation. */
  async ensure(signal?: AbortSignal, argument?: A, mode: "normal" | "deferred" = "normal"): Promise<T> {
    if (this.closed) throw new Error("request-activation.retired");
    signal?.throwIfAborted();
    if (mode === "normal") this.normalWaiters++;
    try { return await this.acquire(signal, argument, mode); }
    finally { if (mode === "normal") this.normalWaiters--; }
  }

  private async acquire(signal: AbortSignal | undefined, argument: A | undefined, mode: "normal" | "deferred"): Promise<T> {
    if (this.closed) throw new Error("request-activation.retired");
    signal?.throwIfAborted();
    let entry = this.current;
    if (entry?.pending && !entry.cancelled && entry.mode === "deferred" && this.normalWaiters > 0) {
      entry.restart = true;
      entry.cancelled = true;
      this.cancel();
    }
    if (entry?.cancelled) {
      await this.wait(entry.promise.then(() => undefined, () => undefined), signal);
      return this.acquire(signal, argument, mode);
    }
    if (!entry) {
      const selected = this.normalWaiters > 0 ? "normal" : mode;
      entry = { promise: this.start(argument as A, selected), pending: true, cancelled: false, restart: false, mode: selected, waiters: new Set() };
      this.current = entry;
      const owned = entry;
      void entry.promise.then(() => {
        owned.pending = false;
        if (owned.cancelled && !this.closed) this.cancel();
        if (owned.cancelled && this.current === owned) this.current = undefined;
      }, () => { owned.pending = false; if (this.current === owned) this.current = undefined; });
    }
    const owned = entry, claimant = Symbol();
    owned.waiters.add(claimant);
    const release = () => {
      if (!owned.waiters.delete(claimant)) return;
      if (owned.pending && owned.waiters.size === 0 && !owned.cancelled) { owned.cancelled = true; this.cancel(); }
    };
    try {
      const result = await this.wait(owned.promise, signal, release);
      if (owned.restart && !signal?.aborted && !this.closed) return this.acquire(signal, argument, mode);
      return result;
    }
    catch (error) {
      if (owned.restart && !signal?.aborted && !this.closed) return this.acquire(signal, argument, mode);
      throw error;
    } finally { release(); }
  }

  /** 🛑️ Prevents new claimants and cancels an activation that is still pending. */
  async retire(): Promise<T | null> {
    this.closed = true;
    this.retirement.abort();
    const entry = this.current;
    if (!entry) return null;
    if (entry.pending && !entry.cancelled) { entry.cancelled = true; this.cancel(); }
    try { return await entry.promise; } catch { return null; }
    finally { if (this.current === entry) this.current = undefined; }
  }

  private wait<V>(work: Promise<V>, signal?: AbortSignal, onAbort?: () => void): Promise<V> {
    return new Promise<V>((resolve, reject) => {
      let finished = false;
      const finish = () => {
        if (finished) return false;
        finished = true;
        signal?.removeEventListener("abort", abort);
        this.retirement.signal.removeEventListener("abort", retired);
        return true;
      };
      const abort = () => {
        if (!finish()) return;
        try { onAbort?.(); } catch (error) { reject(error); return; }
        reject(signal?.reason);
      };
      const retired = () => {
        if (!finish()) return;
        try { onAbort?.(); } catch (error) { reject(error); return; }
        reject(new Error("request-activation.retired"));
      };
      signal?.addEventListener("abort", abort, { once: true });
      this.retirement.signal.addEventListener("abort", retired, { once: true });
      if (signal?.aborted) { abort(); return; }
      if (this.closed) { retired(); return; }
      work.then(value => { if (finish()) resolve(value); }, error => { if (finish()) reject(error); });
    });
  }

}

/** 🛑️ Cancels in-flight invocations belonging to the addressed requester. */
export class InvocationCancellationScope<Key> {
  private readonly claims = new Map<Key, Set<AbortController>>();

  begin(key: Key): { signal: AbortSignal; finish: () => void } {
    const controller = new AbortController();
    const claims = this.claims.get(key) ?? new Set<AbortController>();
    claims.add(controller);
    this.claims.set(key, claims);
    return {
      signal: controller.signal,
      finish: () => {
        claims.delete(controller);
        if (claims.size === 0 && this.claims.get(key) === claims) this.claims.delete(key);
      },
    };
  }

  abort(key: Key, reason?: string): number {
    const claims = this.claims.get(key);
    if (!claims) return 0;
    this.claims.delete(key);
    const count = claims.size;
    for (const controller of claims) controller.abort(reason);
    return count;
  }

  count(key: Key): number {
    return this.claims.get(key)?.size ?? 0;
  }
}

const capturedRequests = new WeakMap<AbortSignal, number>();
/** 🪪️ Marks a signal only while its captured requester owns the invocation. */
export function trustCapturedRequest(signal: AbortSignal): () => void {
  capturedRequests.set(signal, (capturedRequests.get(signal) ?? 0) + 1);
  let held = true;
  return () => {
    if (!held) return;
    held = false;
    const count = capturedRequests.get(signal) ?? 0;
    if (count <= 1) capturedRequests.delete(signal);
    else capturedRequests.set(signal, count - 1);
  };
}
/** 🔎️ Whether this live signal belongs to a captured requester. */
export function isCapturedRequest(signal?: AbortSignal): boolean { return signal !== undefined && !signal.aborted && (capturedRequests.get(signal) ?? 0) > 0; }
