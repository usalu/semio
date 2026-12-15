/** 🧵️ Memory budget and contract of the catalog check pool: the pool holds as many workers as fit the resident-memory budget, never more, the report does not depend on the pool size and cancelling stops it.
 *
 * The subject answers with the owned pool; `🐍️.py` answers the same statements with numpy (the fitting rule over a grid) and `concurrent.futures` (task order and cancellation) and writes `🧫️fixtures/🧵️check-pool-memory/🔣️.json`.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the oracle
 * @see ../../🔨️modules/🗂️catalog/🩺️check/🧵️pool/🟦️.ts — the pool
 * @see https://numpy.org/doc/stable/reference/generated/numpy.floor.html
 */
import { deepStrictEqual, ok, strictEqual } from "node:assert/strict";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { checkAssetDetailed, checkAssetPooled } from "../../🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { CheckPool, workersFitting } from "../../🔨️modules/🗂️catalog/🩺️check/🧵️pool/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { catalogAssetsById } from "../🧰️support/🧊️.ts";

type Fit = { readonly budgetMb: number | null; readonly baseMb: number; readonly perWorkerMb: number; readonly size: number; readonly workers: number };
const values = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🧵️check-pool-memory/🔣️.json", import.meta.url), "utf8")).oracle.values as { readonly fits: readonly Fit[]; readonly serialisedCoils: number };
const options = { samples: 3 };
const fitted = (fit: Fit): number => workersFitting(fit.budgetMb ?? undefined, fit.baseMb, fit.perWorkerMb, fit.size);

let loaded: { readonly asset: Asset; readonly sequential: ReturnType<typeof checkAssetDetailed> } | undefined;
const bench = async () => {
  if (loaded === undefined) {
    const asset = (await catalogAssetsById(["park-bench"])).get("park-bench")!;
    loaded = { asset, sequential: checkAssetDetailed(asset, options) };
  }
  return loaded;
};

async function pooled(size: number, budgetMb?: number): Promise<{ readonly equal: boolean; readonly peak: number }> {
  const { asset, sequential } = await bench();
  const pool = new CheckPool(size, budgetMb);
  try {
    const report = await checkAssetPooled(asset, options, pool);
    deepStrictEqual(report, sequential);
    return { equal: true, peak: pool.peakWorkers };
  } finally {
    await pool.close();
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "fitting-rule": {
      subject: () => {
        for (const fit of values.fits) strictEqual(fitted(fit), fit.workers);
        return { projection: { everyCaseEqualsNumpy: true, caseCount: values.fits.length, oneWorkerBeforeMeasurement: values.fits.filter((fit) => fit.budgetMb !== null && fit.perWorkerMb === 0).every((fit) => fitted(fit) === 1), wholePoolWithoutBudget: values.fits.filter((fit) => fit.budgetMb === null).every((fit) => fitted(fit) === fit.size) } };
      },
    },
    "coils-serialised": {
      subject: () => {
        const workers = workersFitting(1500, 300, 1200, 4);
        strictEqual(workers, values.serialisedCoils);
        return { projection: { workers } };
      },
    },
    "budget-bounded": {
      subject: async () => {
        const { equal, peak } = await pooled(4, 1);
        ok(peak <= 1);
        return { projection: { peakWorkers: peak, sameReport: equal } };
      },
    },
    "same-verdicts": {
      subject: async () => {
        const runs = [await pooled(1), await pooled(2), await pooled(3)];
        return { projection: { sameReport: runs.every((run) => run.equal), morePoolsRanMoreThanOneWorker: runs.slice(1).every((run) => run.peak > 1) } };
      },
    },
    cancellation: {
      subject: async () => {
        const { asset } = await bench();
        const pool = new CheckPool(2);
        const abort = new AbortController();
        const reason = new Error("cancelled by the test");
        let finishedAfterAbort = 0;
        const control = {
          signal: abort.signal,
          progress: () => {
            if (abort.signal.aborted) finishedAfterAbort++;
            else abort.abort(reason);
          },
        };
        let rejected: unknown;
        try {
          await checkAssetPooled(asset, options, pool, control);
        } catch (error) {
          rejected = error;
        } finally {
          await pool.close();
        }
        await new Promise((done) => setTimeout(done, 300));
        return { projection: { rejectedWithReason: rejected === reason, nothingFinishedAfterAbort: finishedAfterAbort === 0 } };
      },
    },
  },
});
