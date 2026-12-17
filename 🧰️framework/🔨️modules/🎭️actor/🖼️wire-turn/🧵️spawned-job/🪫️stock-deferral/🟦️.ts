/** 🪫️ The ledger of running jobs and deferred job starts per actor: a job start the guest defers behind a running job waits here until the actor is quiescent, so renderer doors share one rule. */

/** 🚧️ The refusal of a dispatch that met an exhausted stock while a running job holds it: the dispatch stays queued, nothing is cancelled. */
const STOCK_DEFERRED_PREFIX = "plugin.original-stock-deferred";
export function isStockDeferral(error: unknown): boolean {
  return error instanceof Error && error.message.includes(STOCK_DEFERRED_PREFIX);
}

/** 🗃️ Which jobs each actor runs and which dispatches wait for them to end, so a deferred dispatch retries the moment the actor is quiescent and the host can show it as pending. */
export class ActorJobLedger {
  readonly #jobs = new Map<string, Set<string>>();
  readonly #waiters = new Map<string, Array<() => void>>();
  readonly #deferred = new Map<string, number>();
  readonly #listeners = new Set<(actorId: string, deferred: number) => void>();
  running(actorId: string): number { return this.#jobs.get(actorId)?.size ?? 0; }
  deferred(actorId: string): number { return this.#deferred.get(actorId) ?? 0; }
  begin(actorId: string, job: string): void { const jobs = this.#jobs.get(actorId) ?? new Set<string>(); jobs.add(job); this.#jobs.set(actorId, jobs); }
  end(actorId: string, job: string): void {
    const jobs = this.#jobs.get(actorId);
    if (!jobs?.delete(job) || jobs.size > 0) return;
    this.#jobs.delete(actorId);
    for (const wake of this.#waiters.get(actorId)?.splice(0) ?? []) wake();
  }
  quiescent(actorId: string): Promise<void> {
    if (this.running(actorId) === 0) return Promise.resolve();
    return new Promise((resolve) => { const waiting = this.#waiters.get(actorId) ?? []; waiting.push(resolve); this.#waiters.set(actorId, waiting); });
  }
  defer(actorId: string): () => void {
    this.#deferred.set(actorId, this.deferred(actorId) + 1);
    this.#listeners.forEach((listener) => listener(actorId, this.deferred(actorId)));
    return () => {
      const left = this.deferred(actorId) - 1;
      if (left <= 0) this.#deferred.delete(actorId); else this.#deferred.set(actorId, left);
      this.#listeners.forEach((listener) => listener(actorId, Math.max(left, 0)));
    };
  }
  subscribe(listener: (actorId: string, deferred: number) => void): () => void { this.#listeners.add(listener); return () => { this.#listeners.delete(listener); }; }
}

/** 📒️ The one ledger of running jobs and deferred dispatches per actor. */
export const actorJobs = new ActorJobLedger();

/** ⏳️ Holds a dispatch the guest deferred behind a running job of `actorId` until that actor is quiescent, telling `waiting` when it starts and stops so the task shows it; `false` when the error is no deferral or the host knows no job to wait for, so the caller rethrows. */
export async function awaitStockDeferral(actorId: string, error: unknown, waiting: (waiting: boolean) => void = () => undefined): Promise<boolean> {
  if (!isStockDeferral(error) || actorJobs.running(actorId) === 0) return false;
  const release = actorJobs.defer(actorId);
  waiting(true);
  try { await actorJobs.quiescent(actorId); } finally { release(); waiting(false); }
  return true;
}
