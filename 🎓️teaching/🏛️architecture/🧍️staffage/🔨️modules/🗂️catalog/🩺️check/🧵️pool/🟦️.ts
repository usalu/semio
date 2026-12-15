import { Worker } from "node:worker_threads";
import { fileURLToPath } from "node:url";
import type { Asset } from "../../../../🧬️schema/🟦️.ts";
import type { JobControl } from "../../../🔗️contracts/🟦️.ts";
import type { CheckContext, CheckResult, CheckTask } from "../🟦️.ts";

type Reply = { readonly id: number; readonly result?: CheckResult; readonly error?: string };

/** 📏️ Headroom kept over the measured resident memory of a worker, as a factor: tasks of one asset differ in what they hold. */
export const WORKER_HEADROOM = 1.25;

/** 🧮️ How many workers (at least 1, at most `size`) fit in `budgetMb` of resident memory when the process holds `baseMb` without workers and one busy worker has been measured to add at most `perWorkerMb`; with no measurement yet (`perWorkerMb` 0) one worker, so that the first measurement is taken before the pool grows. No budget, no limit.
 *
 * @see ../../../../🧪️tests/🧵️check-pool-memory/🟦️.ts */
export function workersFitting(budgetMb: number | undefined, baseMb: number, perWorkerMb: number, size: number): number {
  if (budgetMb === undefined) return size;
  if (perWorkerMb <= 0) return 1;
  return Math.max(1, Math.min(size, Math.floor((budgetMb - baseMb) / (perWorkerMb * WORKER_HEADROOM))));
}

const residentMb = (): number => process.memoryUsage.rss() / 1048576;

/** 🧵️ A pool of up to `size` worker threads that run the independent tasks of an asset check ({@link CheckTask}) and hand the results back in task order, so a report does not depend on the pool size; tasks are dealt to whichever worker is free and a cancelled `control.signal` stops the workers at once.
 *
 * With a `budgetMb` the pool never exceeds it: it starts with one worker, measures the resident memory of the process while that worker is busy and only adds workers that {@link workersFitting} says fit; when the process grows past the budget anyway it stops the newest busy workers and deals their tasks again (down to one worker, which is the least it can do). So the pool is serial for an asset whose evaluation holds gigabytes, and wide for a small one.
 *
 * @see ../👷️worker/🟦️.ts — the worker entry */
export class CheckPool {
  private live: Worker[] = [];
  private perWorkerMb = 0;
  private baseMb = 0;
  peakWorkers = 0;

  readonly size: number;readonly budgetMb?: number;
  constructor(size: number, budgetMb?: number) {this.size=size;this.budgetMb=budgetMb;}

  private entry = fileURLToPath(new URL("../👷️worker/🟦️.ts", import.meta.url));

  /** ▶️ Runs the tasks of one asset and resolves with their results in task order; rejects with the first task error or the abort reason. `control.progress` reports the finished tasks. */
  run(asset: Asset, context: CheckContext, tasks: readonly CheckTask[], control: JobControl = {}): Promise<CheckResult[]> {
    const results: CheckResult[] = new Array(tasks.length);
    if (tasks.length === 0) return Promise.resolve(results);
    return new Promise((resolve, reject) => {
      const again: number[] = [];
      const inflight = new Map<Worker, number>();
      let next = 0;
      let done = 0;
      let settled = false;
      const cleanups = new Map<Worker, () => void>();
      this.baseMb = residentMb() - this.live.length * this.perWorkerMb;
      const finish = (error?: unknown): void => {
        if (settled) return;
        settled = true;
        clearInterval(timer);
        for (const cleanup of cleanups.values()) cleanup();
        cleanups.clear();
        control.signal?.removeEventListener("abort", onAbort);
        if (error === undefined) resolve(results);
        else reject(error);
      };
      const onAbort = (): void => {
        for (const worker of this.live) void worker.terminate();
        this.live = [];
        finish(control.signal?.reason ?? new Error("cancelled"));
      };
      const remaining = (): number => again.length + tasks.length - next;
      const feed = (worker: Worker): void => {
        const id = again.length > 0 ? again.shift()! : next < tasks.length ? next++ : -1;
        if (id < 0) return;
        inflight.set(worker, id);
        worker.postMessage({ type: "task", id, task: tasks[id] });
      };
      const retire = (worker: Worker): void => {
        const id = inflight.get(worker);
        inflight.delete(worker);
        if (id !== undefined) again.push(id);
        cleanups.get(worker)?.();
        cleanups.delete(worker);
        this.live = this.live.filter((other) => other !== worker);
        void worker.terminate();
      };
      const measure = (): void => {
        if (this.budgetMb === undefined) return;
        const busy = inflight.size;
        if (busy === 0) return;
        this.perWorkerMb = Math.max(this.perWorkerMb, (residentMb() - this.baseMb) / busy);
      };
      const attach = (worker: Worker): void => {
        const onMessage = (reply: Reply): void => {
          if (reply.error !== undefined) return finish(new Error(reply.error));
          inflight.delete(worker);
          results[reply.id] = reply.result!;
          done++;
          control.progress?.(done, tasks.length, asset.title);
          if (done === tasks.length) return finish();
          measure();
          if (this.live.length > this.limit()) retire(worker);
          else feed(worker);
          balance();
        };
        const onError = (error: unknown): void => finish(error);
        worker.on("message", onMessage);
        worker.once("error", onError);
        cleanups.set(worker, () => {
          worker.off("message", onMessage);
          worker.off("error", onError);
        });
        worker.postMessage({ type: "init", asset, context });
        feed(worker);
      };
      const balance = (): void => {
        if (settled) return;
        const limit = this.limit();
        if (this.budgetMb !== undefined && residentMb() > this.budgetMb)
          while (this.live.length > 1 && inflight.size > 1 && residentMb() > this.budgetMb) retire([...inflight.keys()].pop()!);
        while (this.live.length < limit && remaining() > inflight.size) {
          const worker = new Worker(this.entry);
          this.live.push(worker);
          attach(worker);
        }
        this.peakWorkers = Math.max(this.peakWorkers, this.live.length);
      };
      const timer = setInterval(() => {
        measure();
        balance();
      }, 100);
      if (control.signal?.aborted) return onAbort();
      control.signal?.addEventListener("abort", onAbort, { once: true });
      for (const worker of this.live.slice(0, tasks.length)) attach(worker);
      if (this.live.length === 0) {
        const worker = new Worker(this.entry);
        this.live.push(worker);
        attach(worker);
      }
      balance();
    });
  }

  private limit(): number {
    return workersFitting(this.budgetMb, this.baseMb, this.perWorkerMb, this.size);
  }

  /** 🛑️ Stops every worker. */
  async close(): Promise<void> {
    const stopping = this.live.map((worker) => worker.terminate());
    this.live = [];
    await Promise.all(stopping);
  }
}
