//#region 🔔️WaitForEvent
/** 🔔️ Subscribes `handler` to fire on the next occurrence and returns an unsubscribe. */
export type EventSubscribe<T> = (handler: (value: T) => void) => () => void;

/** ⚙️ Options for {@link waitForEvent}. */
export interface WaitForEventOptions {
  readonly signal?: AbortSignal;
}

/**
 * 🚪️ One-shot event-driven gate: resolves with the first value `subscribe` delivers, or
 * rejects if `signal` aborts first (including if it is already aborted). The subscription is torn
 * down on both exit paths — no listener survives past this call, unlike a fixed `setTimeout` wait
 * that either fires early/late or leaks if nothing ever arrives.
 * Einmaliges ereignisgesteuertes Warten: löst beim ersten Ereignis auf oder lehnt bei Abbruch ab; das
 * Abonnement wird in beiden Fällen entfernt.
 */
export function waitForEvent<T>(subscribe: EventSubscribe<T>, options?: WaitForEventOptions): Promise<T> {
  const signal = options?.signal;
  return new Promise<T>((resolve, reject) => {
    if (signal?.aborted) {
      reject(signal.reason ?? new Error("waitForEvent: aborted"));
      return;
    }
    let unsubscribe: (() => void) | null = null;
    function cleanup(): void {
      unsubscribe?.();
      unsubscribe = null;
      signal?.removeEventListener("abort", onAbort);
    }
    function onAbort(): void {
      cleanup();
      reject(signal!.reason ?? new Error("waitForEvent: aborted"));
    }
    unsubscribe = subscribe((value) => {
      cleanup();
      resolve(value);
    });
    signal?.addEventListener("abort", onAbort, { once: true });
  });
}
//#endregion 🔔️WaitForEvent

//#region 💤️SleepUnlessAborted
/**
 * 💤️ Sleeps `milliseconds` (an infinite time waits for the abort or the wake only) and resolves early, never rejecting, when `signal`
 * aborts or when the `wake` that `arm` receives is called. The timer and the abort listener are removed on every path, so a loop that
 * sleeps on one long-lived signal keeps no listener per turn: a listener left behind retains its closure until the signal ends and makes
 * every later `addEventListener` on that signal scan all of them (308 µs instead of 2 µs per add after 20 000 turns).
 * Schläft `milliseconds` und endet früher, ohne Fehler, bei Abbruch oder Weckruf; Timer und Abbruch-Zuhörer werden auf jedem Weg entfernt.
 * @see ./🧪️tests/🔣️.json
 */
export function sleepUnlessAborted(milliseconds: number, signal?: AbortSignal, arm?: (wake: () => void) => void): Promise<void> {
  return new Promise<void>((resolve) => {
    if (signal?.aborted) { resolve(); return; }
    let timer: ReturnType<typeof setTimeout> | undefined;
    const finish = (): void => {
      if (timer !== undefined) clearTimeout(timer);
      timer = undefined;
      signal?.removeEventListener("abort", finish);
      resolve();
    };
    if (Number.isFinite(milliseconds)) timer = setTimeout(finish, Math.max(0, milliseconds));
    signal?.addEventListener("abort", finish, { once: true });
    arm?.(finish);
  });
}
//#endregion 💤️SleepUnlessAborted

//#region ⏰️WithDeadline
/**
 * ⏰️ Runs `work` with a signal of its own that aborts when `milliseconds` pass (reason: a `TimeoutError` `DOMException`, as
 * `AbortSignal.timeout` gives) or when `signal` aborts (its reason); an already aborted `signal` hands `work` an aborted one. The timer and
 * the one abort listener on `signal` are removed when `work` settles, so thousands of calls on one long-lived signal keep nothing: a
 * composite `AbortSignal.any([AbortSignal.timeout(…), signal])` per call is retained by the runtime long after it fired (about 80 MB per
 * 20 000 calls under Bun) and its timer outlives the call. The own signal is aborted on release because Bun's `fetch` keeps every signal it was given alive until that signal aborts (1000 calls kept 1001 signals).
 * Führt `work` mit einem eigenen Signal aus, das nach `milliseconds` oder mit `signal` abbricht; Timer und Zuhörer werden danach entfernt.
 * @see ./🧪️tests/⏰️deadline/🔣️.json
 */
export async function withDeadline<T>(milliseconds: number, signal: AbortSignal | undefined, work: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const deadline = openDeadline(milliseconds, signal);
  try { return await work(deadline.signal); }
  finally { deadline.release(); }
}

/**
 * 🔓️ Opens a deadline whose lifetime can be transferred to a stream. Release it when the stream ends or is discarded.
 * @see ./🧪️tests/⏰️deadline/🔣️.json
 */
export function openDeadline(milliseconds: number, signal?: AbortSignal): Readonly<{ signal: AbortSignal; release: () => void }> {
  const controller = new AbortController();
  let timer: ReturnType<typeof setTimeout> | undefined;
  const unlink = followAbort(controller, signal);
  const release = (): void => {
    if (timer !== undefined) clearTimeout(timer);
    unlink();
    controller.signal.removeEventListener("abort", release);
    if (!controller.signal.aborted) controller.abort(new DOMException("The deadline was released.", "AbortError"));
  };
  if (!controller.signal.aborted) {
    controller.signal.addEventListener("abort", release, { once: true });
    if (Number.isFinite(milliseconds)) timer = setTimeout(() => controller.abort(new DOMException("The operation timed out.", "TimeoutError")), Math.max(0, milliseconds));
  }
  return { signal: controller.signal, release };
}
//#endregion ⏰️WithDeadline

//#region 🔗️FollowAbort
/**
 * 🔗️ Makes `controller` abort with the reason of `signal` when `signal` aborts (at once when it already has) and answers the release
 * that removes the one listener again. A local controller that follows a long-lived signal this way and is released in `finally` keeps
 * nothing per call, unlike a composite `AbortSignal.any([signal, local.signal])`, which the runtime retains with its listeners after it
 * fired. Use `withDeadline` when the composite also carries a timeout.
 * Lässt `controller` mit dem Grund von `signal` abbrechen, bis die zurückgegebene Freigabe den einen Zuhörer wieder entfernt.
 * @see ./🧪️tests/🔗️follow/🔣️.json
 */
export function followAbort(controller: AbortController, signal: AbortSignal | undefined): () => void {
  if (signal === undefined) return () => {};
  if (signal.aborted) { controller.abort(signal.reason); return () => {}; }
  const forward = (): void => controller.abort(signal.reason);
  signal.addEventListener("abort", forward, { once: true });
  return () => signal.removeEventListener("abort", forward);
}
//#endregion 🔗️FollowAbort
