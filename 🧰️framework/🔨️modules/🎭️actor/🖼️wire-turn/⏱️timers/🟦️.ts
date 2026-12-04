/** ⏱️ Owns one actor activation’s guest timer effects until delivery or retirement. */
export function createActorTimers(
  scheduler: { schedule(run: () => void, delayMs: number): () => void },
  live: () => boolean,
  deliver: (id: bigint) => Promise<void>,
  onError: (error: unknown) => void,
) {
  type Timer = { id: bigint; cancel: () => void; first: boolean };
  const timers = new Set<Timer>();
  const pending = new Set<bigint>();
  let disposed = false;
  const arm = ({ id, afterMs, repeat }: { id: bigint; afterMs: number; repeat: boolean }): void => {
    if (disposed || !live()) throw new Error("actor-timer.retired");
    if (typeof id !== "bigint" || id < 0n || id > 0xffffffffffffffffn || !Number.isInteger(afterMs) || afterMs < 0 || afterMs > 0xffffffff || typeof repeat !== "boolean") throw new Error("actor-timer.invalid");
    if (pending.has(id)) throw new Error("actor-timer.duplicate");
    const timer: Timer = { id, cancel: () => {}, first: true };
    pending.add(id); timers.add(timer);
    const forget = () => { if (timer.first) pending.delete(id); timers.delete(timer); };
    const schedule = (delay: number) => {
      const chunk = Math.min(delay, 2_147_483_647);
      timer.cancel = scheduler.schedule(() => {
        if (!timers.has(timer)) return;
        if (disposed || !live()) { forget(); return; }
        if (delay > chunk) { try { schedule(delay - chunk); } catch (error) { forget(); onError(error); } return; }
        if (timer.first) { pending.delete(id); timer.first = false; }
        let delivery: Promise<void>;
        try { delivery = deliver(id); } catch (error) { forget(); onError(error); return; }
        void delivery.then(() => {
          if (!timers.has(timer)) return;
          if (repeat && !disposed && live()) { try { schedule(Math.max(afterMs, 1)); } catch (error) { forget(); onError(error); } } else forget();
        }, error => { if (!timers.has(timer)) return; forget(); onError(error); });
      }, chunk);
    };
    try { schedule(afterMs); } catch (error) { forget(); throw error; }
  };
  const dispose = (): void => { disposed = true; for (const timer of timers) timer.cancel(); timers.clear(); pending.clear(); };
  return { arm, dispose, pending: () => timers.size };
}

/** 🚪️ Holds due timer events until the lifecycle owner admits their original turns. */
export function createOpeningTimerQueue() {
  type Entry = { readonly id: bigint; readonly complete: () => void; readonly fail: (error: unknown) => void; readonly release: () => void };
  const queued: Entry[] = [];
  const owned = new Set<Entry>();
  let waiter: { resolve: (entry: Entry | undefined) => void; signal?: AbortSignal; abort: () => void } | undefined;
  let closed: { reason: unknown } | undefined;
  const wake = (entry: Entry | undefined): void => { const current = waiter; if (!current) return; waiter = undefined; current.signal?.removeEventListener("abort", current.abort); current.resolve(entry); };
  const deliver = (id: bigint): Promise<void> => new Promise((resolve, reject) => {
    if (closed) { reject(closed.reason); return; }
    const entry: Entry = { id, complete: () => { if (owned.delete(entry)) resolve(); }, fail: error => { if (owned.delete(entry)) reject(error); }, release: () => { if (!owned.has(entry) || queued.includes(entry)) return; if (waiter) wake(entry); else queued.unshift(entry); } };
    owned.add(entry);
    if (waiter) wake(entry); else queued.push(entry);
  });
  const take = (): Entry | undefined => queued.shift();
  const next = (signal?: AbortSignal): Promise<Entry | undefined> => {
    if (signal?.aborted) return Promise.resolve(undefined);
    const entry = take();
    if (entry || closed) return Promise.resolve(entry);
    if (waiter) return Promise.reject(new Error("actor-timer.opening-waiter-exists"));
    return new Promise(resolve => { const abort = () => wake(undefined); waiter = { resolve, signal, abort }; signal?.addEventListener("abort", abort, { once: true }); if (signal?.aborted) wake(undefined); });
  };
  const close = (reason: unknown): void => {
    if (closed) return;
    closed = { reason }; queued.length = 0;
    for (const entry of [...owned]) entry.fail(reason);
    wake(undefined);
  };
  return { deliver, take, next, close };
}

/** 🚪️ Advances opening with the lifecycle owner and retains the turn that carries its receipt. */
export async function continueOpeningWithTimers<T>(first: T, ports: { opening: () => boolean; moreWork: (turn: T) => boolean; quiet: (turn: T) => boolean; poll: () => Promise<T>; pollTimer: (id: bigint) => Promise<T>; timersPending: () => boolean; take: () => { id: bigint; complete: () => void; fail: (error: unknown) => void } | undefined; next: () => Promise<{ id: bigint; complete: () => void; fail: (error: unknown) => void } | undefined> }): Promise<T> {
  let turn = first;
  for (let count = 0; count < 1024; count++) {
    if (!ports.opening() || !ports.quiet(turn)) return turn;
    let timer = ports.take();
    if (!timer && ports.moreWork(turn)) { turn = await ports.poll(); continue; }
    if (!timer && ports.timersPending()) timer = await ports.next();
    if (!timer) return turn;
    try { turn = await ports.pollTimer(timer.id); timer.complete(); await Promise.resolve(); } catch (error) { timer.fail(error); throw error; }
  }
  throw new Error("actor-lifecycle.open-crossing-limit");
}
