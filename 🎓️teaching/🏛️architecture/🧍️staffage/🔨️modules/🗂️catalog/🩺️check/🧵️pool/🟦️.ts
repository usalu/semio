import { Worker } from "node:worker_threads";
import { fileURLToPath } from "node:url";
import type { Asset } from "../../../../🧬️schema/🟦️.ts";
import type { JobControl } from "../../../🔗️contracts/🟦️.ts";
import type { CheckContext, CheckResult, CheckTask } from "../🟦️.ts";

type Reply = { readonly id: number; readonly result?: CheckResult; readonly error?: string };

/** 🧵️ A pool of worker threads that run the independent tasks of an asset check ({@link CheckTask}) and hand the results back in task order, so a report does not depend on the pool size; tasks are dealt to whichever worker is free and a cancelled `control.signal` stops the workers at once. Each worker holds one asset at a time (its clone and the scale resolutions measured once), so the memory of a check grows by about one asset and its caches per worker.
 *
 * @see ../👷️worker/🟦️.ts — the worker entry */
export class CheckPool {
  private readonly workers: Worker[] = [];

  constructor(readonly size: number) {
    const entry = fileURLToPath(new URL("../👷️worker/🟦️.ts", import.meta.url));
    for (let at = 0; at < size; at++) this.workers.push(new Worker(entry));
  }

  /** ▶️ Runs the tasks of one asset and resolves with their results in task order; rejects with the first task error or the abort reason. `control.progress` reports the finished tasks. */
  run(asset: Asset, context: CheckContext, tasks: readonly CheckTask[], control: JobControl = {}): Promise<CheckResult[]> {
    const results: CheckResult[] = new Array(tasks.length);
    if (tasks.length === 0) return Promise.resolve(results);
    return new Promise((resolve, reject) => {
      let next = 0;
      let done = 0;
      let settled = false;
      const cleanups: (() => void)[] = [];
      const finish = (error?: unknown): void => {
        if (settled) return;
        settled = true;
        for (const cleanup of cleanups) cleanup();
        if (error === undefined) resolve(results);
        else reject(error);
      };
      const onAbort = (): void => {
        for (const worker of this.workers) void worker.terminate();
        finish(control.signal?.reason ?? new Error("cancelled"));
      };
      if (control.signal?.aborted) return onAbort();
      control.signal?.addEventListener("abort", onAbort, { once: true });
      cleanups.push(() => control.signal?.removeEventListener("abort", onAbort));
      for (const worker of this.workers.slice(0, tasks.length)) {
        const feed = (): void => {
          if (next < tasks.length) worker.postMessage({ type: "task", id: next, task: tasks[next++] });
        };
        const onMessage = (reply: Reply): void => {
          if (reply.error !== undefined) return finish(new Error(reply.error));
          results[reply.id] = reply.result!;
          control.progress?.(++done, tasks.length, asset.title);
          if (done === tasks.length) finish();
          else feed();
        };
        const onError = (error: unknown): void => finish(error);
        worker.on("message", onMessage);
        worker.once("error", onError);
        cleanups.push(() => {
          worker.off("message", onMessage);
          worker.off("error", onError);
        });
        worker.postMessage({ type: "init", asset, context });
        feed();
      }
    });
  }

  /** 🛑️ Stops every worker. */
  async close(): Promise<void> {
    await Promise.all(this.workers.map((worker) => worker.terminate()));
  }
}
