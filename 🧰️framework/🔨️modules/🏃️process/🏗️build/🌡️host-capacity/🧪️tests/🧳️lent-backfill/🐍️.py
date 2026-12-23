"""🧳️ Independent Python oracle (standard library only) of the backfill of lent requests, the work of another machine: the local requests of the queue are decided first, in order, each admitted when its memory fits what is left; the head of the waiting local requests holds the lent class back only for the memory it needs once the host is drained (the ones behind it run after it and hold back nothing of their own, one that can never fit this host, above the memory within the budget, never leads), so a lent request is admitted when it fits now and its memory stays within what the drained host leaves after that head, the lent units that run already and the lent requests admitted before it. Reads the numbers from the policy of the decision fixtures. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import importlib.util
from pathlib import Path
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MEMORY = json.load(open(os.environ.get("BASE_FIXTURE") or os.path.join(HERE, "..", "🧫️fixtures", "🔣️.json"), encoding="utf-8"))["policy"]["memory"]
TARGET = os.path.join(HERE, "🔣️.json")
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)


def floor_of(total):
    return min(total, max(MEMORY["floorMinimumMegabytes"], min(MEMORY["floorMaximumMegabytes"], total * MEMORY["floorBasisPoints"] // 10000)))


def decide(total, available, grants, locals_, lents, running):
    floor = floor_of(total)
    cap = max(0, total - floor)
    managed = sum(grants) + sum(running)
    share = max(0, cap - max(0, total - available - managed))
    room_observed = available - floor
    room_budget = share * MEMORY["budgetBasisPoints"] // 10000 - managed
    drained = min(min(available + managed, total) - floor, share * MEMORY["budgetBasisPoints"] // 10000)
    limit = cap * MEMORY["budgetBasisPoints"] // 10000
    head = 0
    verdicts = []
    for megabytes in locals_:
        need = min(megabytes, cap)
        if need <= room_observed and need <= room_budget:
            room_observed -= need
            room_budget -= need
            verdicts.append("admit")
        else:
            if megabytes <= limit and head == 0:
                head = need
            verdicts.append("memory")
    waiting = any(row != "admit" and megabytes <= limit for row, megabytes in zip(verdicts, locals_))
    taken = sum(running)
    lent = []
    for megabytes in lents:
        need = min(megabytes, cap)
        if waiting and need > drained - head - taken:
            lent.append("queue-order")
        elif need <= room_observed and need <= room_budget:
            room_observed -= need
            room_budget -= need
            taken += need
            lent.append("admit")
        else:
            lent.append("memory")
    return verdicts, lent


def build():
    rows = []
    for total in (16384, 32768):
        for available in (4500, 9000, 14000):
            for grants in ([], [3000], [3000, 3000]):
                for locals_ in ([], [1536], [6000], [9000], [20000], [6000, 1536], [20000, 1536], [9000, 9000]):
                    for lents in ([512], [2048], [2048, 2048, 2048], [4096], [1536, 6000]):
                        for running in ([], [1536], [1536, 1536]):
                            if available + sum(grants) + sum(running) > total:
                                continue
                            verdicts, lent = decide(total, available, grants, locals_, lents, running)
                            rows.append({"totalMegabytes": total, "availableMegabytes": available, "grants": grants, "running": running, "locals": locals_, "lents": lents, "local": verdicts, "lent": lent})
    return {"cases": rows}


if __name__ == "__main__":
    fixture_update.expect_fixture(TARGET, '{"cases": [\n' + ",\n".join(json.dumps(row) for row in build()["cases"]) + "\n]}\n")
