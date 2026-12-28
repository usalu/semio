/** ⏱️ What one paced progress refresh needs from its owner: how to apply a scope, how to join two owed scopes, and a clock. */
export type ProgressRefreshPacerPortsV1<Scope> = Readonly<{
  apply: (scope: Scope) => Promise<unknown>;
  merge: (owed: Scope, next: Scope) => Scope;
  now?: () => number;
  setTimer?: (run: () => void, milliseconds: number) => unknown;
  clearTimer?: (timer: unknown) => void;
}>;

/** 🚦️ The shortest time between the starts of two progress refreshes. */
export const PROGRESS_REFRESH_GAP_MS = 100;

/** ⚖️ How many times its own duration a progress refresh waits before the next one may start. */
export const PROGRESS_REFRESH_REST_FACTOR = 4;

/** 🪫️ Paces the refreshes a running operation asks for, so that drawing its progress never takes the main thread from the
 * turns that do the work: the first request runs at once, later ones join into one owed scope that runs when the gap and
 * the rest after the last refresh have passed. The last owed scope is always applied, also on disposal. A time clock, never
 * an animation frame: a background page keeps its pace. */
export function createProgressRefreshPacerV1<Scope>(ports: ProgressRefreshPacerPortsV1<Scope>): Readonly<{ request: (scope: Scope) => void; dispose: () => void }> {
  const now = ports.now ?? (() => performance.now());
  const setTimer = ports.setTimer ?? ((run: () => void, milliseconds: number) => setTimeout(run, milliseconds));
  const clearTimer = ports.clearTimer ?? ((timer: unknown) => clearTimeout(timer as ReturnType<typeof setTimeout>));
  let owed: { scope: Scope } | null = null;
  let timer: { handle: unknown } | null = null;
  let running = false;
  let disposed = false;
  let notBefore = 0;

  const run = (): void => {
    timer = null;
    if (!owed || running) return;
    const { scope } = owed;
    owed = null;
    running = true;
    const started = now();
    const settled = (): void => {
      running = false;
      notBefore = started + Math.max(PROGRESS_REFRESH_GAP_MS, (now() - started) * (1 + PROGRESS_REFRESH_REST_FACTOR));
      schedule();
    };
    void ports.apply(scope).then(settled, settled);
  };
  const schedule = (): void => {
    if (disposed || running || timer || !owed) return;
    const wait = notBefore - now();
    if (wait <= 0) run();
    else timer = { handle: setTimer(run, wait) };
  };

  return {
    request(scope) {
      if (disposed) return;
      owed = { scope: owed ? ports.merge(owed.scope, scope) : scope };
      schedule();
    },
    dispose() {
      disposed = true;
      if (timer) clearTimer(timer.handle);
      timer = null;
      const last = owed;
      owed = null;
      if (last) void ports.apply(last.scope).catch(() => undefined);
    },
  };
}
