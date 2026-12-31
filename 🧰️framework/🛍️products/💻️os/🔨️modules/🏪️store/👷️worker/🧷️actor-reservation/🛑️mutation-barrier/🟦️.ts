/** 🎟️ One admitted action or a dependent operation that outlives its reply. */
export interface ActorMutationHoldV1 {
  current(): boolean;
  hold(): ActorMutationHoldV1;
  finish(confirmed: boolean): void;
}

/** 🚦️ Stop new actions during a snapshot and account for every admitted result. */
export class ActorMutationBarrierV1 {
  private closed = false;
  private pending = 0;
  private invalid = false;
  private readonly capacity: number;
  private paused?: (ready: boolean) => void;

  constructor(capacity: number) {
    this.capacity = capacity;
  }

  admit(): ActorMutationHoldV1 | null {
    if (this.closed || this.paused || this.pending >= this.capacity) return null;
    return this.acquire();
  }

  private acquire(): ActorMutationHoldV1 {
    this.pending++;
    let active = true;
    const current = () => active && !this.closed;
    return {
      current,
      hold: () => {
        if (!current() || this.pending >= this.capacity) {
          this.invalidate();
          throw new Error("action-busy");
        }
        return this.acquire();
      },
      finish: confirmed => {
        if (!active) return;
        active = false;
        this.pending--;
        if (!confirmed) this.invalidate();
        else if (!this.pending) this.paused?.(!this.invalid);
      },
    };
  }

  invalidate() {
    this.invalid = true;
    this.paused?.(false);
  }

  pause() {
    if (this.closed || this.paused) return null;
    const waiters = new Set<(ready: boolean) => void>();
    const settle = (ready: boolean) => {
      for (const resolve of waiters) resolve(ready);
    };
    this.paused = settle;
    return {
      current: () => !this.closed && !this.invalid && this.paused === settle,
      wait: (signal: AbortSignal) => new Promise<boolean>(resolve => {
        if (signal.aborted || this.closed || this.invalid || this.paused !== settle) return resolve(false);
        if (!this.pending) return resolve(true);
        const finish = (ready: boolean) => {
          waiters.delete(finish);
          signal.removeEventListener("abort", abort);
          resolve(ready);
        };
        const abort = () => finish(false);
        waiters.add(finish);
        signal.addEventListener("abort", abort, { once: true });
      }),
      release: () => {
        if (this.paused !== settle) return;
        this.paused = undefined;
        settle(false);
      },
    };
  }

  close() {
    this.closed = true;
    this.invalidate();
  }
}
