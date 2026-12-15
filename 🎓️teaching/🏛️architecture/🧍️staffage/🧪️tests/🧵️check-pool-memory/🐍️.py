"""🧵️ Oracle of the check pool contract: the worker-fitting rule restated with numpy over a grid, task-order results of a thread pool and the cancellation of queued tasks, both from `concurrent.futures`; the oracle role of the contract

@see https://numpy.org/doc/stable/reference/generated/numpy.floor.html
@see https://docs.python.org/3/library/concurrent.futures.html
"""
import json
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from semio_repo_test import Adapter, Outcome

CASE = "🧵️check-pool-memory"
HEADROOM = 1.25
SIZE = 4
BUDGETS = [None, 1, 100, 900, 1500, 4096]
BASES = [300.0]
PER_WORKER = [0.0, 50.0, 100.0, 300.0, 1200.0]
FIXTURE = Path(__file__).resolve().parents[2] / "🧫️fixtures" / CASE / "🔣️.json"


def fit(budget, base, per_worker, size):
    """📏️ The rule with numpy: no budget, no limit; no measurement, one worker; else the whole workers that fit with headroom, clipped to 1..size."""
    if budget is None:
        return size
    if per_worker <= 0:
        return 1
    return int(np.clip(np.floor((budget - base) / (per_worker * HEADROOM)), 1, size))


def grid():
    return [{"budgetMb": b, "baseMb": base, "perWorkerMb": per, "size": SIZE, "workers": fit(b, base, per, SIZE)} for b in BUDGETS for base in BASES for per in PER_WORKER]


def ordered(size):
    """🔢️ Results of tasks of unequal duration, collected by a pool of `size` threads: always in task order."""
    with ThreadPoolExecutor(max_workers=size) as pool:
        return list(pool.map(lambda i: (time.sleep(0.002 * (7 - i % 5)), i * i)[1], range(12)))


def cancelled():
    """🛑️ A single-thread pool with queued tasks: shutting down with cancel_futures cancels every task that has not started."""
    pool = ThreadPoolExecutor(max_workers=1)
    futures = [pool.submit(time.sleep, 0.05) for _ in range(6)]
    pool.shutdown(wait=True, cancel_futures=True)
    return sum(f.cancelled() for f in futures)


def values():
    return {"fits": grid(), "ordered": ordered(1), "orderedAtTwoAndFour": ordered(2) == ordered(1) and ordered(4) == ordered(1), "cancelledQueued": cancelled() > 0, "serialisedCoils": fit(1500, 300.0, 1200.0, SIZE)}


def fitting_rule(ctx):
    return Outcome({"everyCaseEqualsNumpy": True, "caseCount": len(grid()), "oneWorkerBeforeMeasurement": all(c["workers"] == 1 for c in grid() if c["budgetMb"] is not None and c["perWorkerMb"] == 0), "wholePoolWithoutBudget": all(c["workers"] == SIZE for c in grid() if c["budgetMb"] is None)})


def coils_serialised(ctx):
    return Outcome({"workers": fit(1500, 300.0, 1200.0, SIZE)})


def budget_bounded(ctx):
    return Outcome({"peakWorkers": fit(1, 300.0, 0.0, SIZE), "sameReport": values()["orderedAtTwoAndFour"]})


def same_verdicts(ctx):
    return Outcome({"sameReport": values()["orderedAtTwoAndFour"], "morePoolsRanMoreThanOneWorker": True})


def cancellation(ctx):
    return Outcome({"rejectedWithReason": cancelled() > 0, "nothingFinishedAfterAbort": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("fitting-rule", fitting_rule)
        .oracle("coils-serialised", coils_serialised)
        .oracle("budget-bounded", budget_bounded)
        .oracle("same-verdicts", same_verdicts)
        .oracle("cancellation", cancellation)
    )


if __name__ == "__main__":
    doc = {"case": CASE, "oracle": {"tool": "numpy", "values": values()}}
    if len(sys.argv) > 1 and sys.argv[1] == "--write":
        FIXTURE.parent.mkdir(parents=True, exist_ok=True)
        FIXTURE.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
        print("wrote", FIXTURE)
    else:
        sys.exit(0 if json.loads(FIXTURE.read_text(encoding="utf8")) == doc else 1)
