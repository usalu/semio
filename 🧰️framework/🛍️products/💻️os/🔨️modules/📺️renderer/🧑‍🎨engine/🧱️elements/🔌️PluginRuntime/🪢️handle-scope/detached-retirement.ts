export type DetachedPluginRetirement = {
  release(): void;
  retire(dispose: () => Promise<void>, options?: { readonly defer?: boolean; readonly canRetry?: (error: unknown) => boolean }): void;
};

export class PluginHandleRetirementError extends AggregateError {
  readonly retryable: boolean;
  constructor(failures: unknown[], retryable: boolean, message = "plugin-handle.retirement-failed") {
    super(failures, message);
    this.retryable = retryable;
  }
}

/** 🧾️ Retains completed close steps until the exact actor and its local projection are released. */
export function createClosedPluginInstances() {
  const pending = new Map<number, string>();
  return {
    actorFor: (instance: number) => pending.get(instance),
    pendingInstances: () => pending.keys(),
    async release(instance: number, actor: string, close: () => Promise<void>, remove: () => void) {
      const current = pending.get(instance);
      if (current !== undefined && current !== actor) throw new Error("plugin-retirement.owner-changed");
      if (current === undefined) {
        await close();
        pending.set(instance, actor);
      }
      remove();
      pending.delete(instance);
    },
  };
}

/** 🧹️ Holds a bounded lifetime reservation until a detached plugin owner has settled. */
export function createDetachedPluginRetirements(signal: AbortSignal | undefined, report: (error: unknown) => void, limit = 4096) {
  let owned = 0;
  const retained = new Set<() => Promise<void>>();
  signal?.addEventListener("abort", () => retained.clear(), { once: true });
  const wait = (delay: number) => new Promise<void>(resolve => {
    const wake = () => { clearTimeout(timer); signal?.removeEventListener("abort", wake); resolve(); };
    const timer = setTimeout(wake, delay);
    signal?.addEventListener("abort", wake, { once: true });
    if (signal?.aborted) wake();
  });
  const reserve = (): DetachedPluginRetirement => {
    signal?.throwIfAborted();
    if (owned >= limit) throw new Error("plugin-retirement.capacity");
    owned++;
    let settled = false;
    return {
      release() {
        if (settled) return;
        settled = true;
        owned--;
      },
      retire(dispose, { defer, canRetry } = {}) {
        if (settled) return;
        settled = true;
        retained.add(dispose);
        const run = async () => {
          let delay = 100;
          let reported = false;
          if (defer) await wait(delay);
          while (!signal?.aborted) {
            try { await dispose(); break; }
            catch (error) {
              if (!reported) { report(error); reported = true; }
              if (canRetry ? !canRetry(error) : error instanceof PluginHandleRetirementError && !error.retryable) return;
              await wait(delay);
              delay = Math.min(delay * 2, 5_000);
            }
          }
          retained.delete(dispose);
          owned--;
        };
        void run();
      },
    };
  };
  return { reserve };
}
