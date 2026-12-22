"""🫥️ Independent Python oracle (standard library only) of the priority classes of the host capacity queue: which waiting request holds back which class. It reads the class table of `Protocol.classes` from the schema and the memory policy from the vectors header, decides a queue of local requests and requests of the lent class on one host in service order (the order of `Protocol.priorityOrder`, then arrival) and writes the vectors. A waiting request of a class reserves the memory it needs against exactly the classes it holds back: `batch` and `interactive` hold back `speculative` and `lent`, `background` only `speculative`, so a publication of the machine itself never refuses the work of the fleet.

    python3 🐍️.py            rewrites 🔣️.json
    python3 🐍️.py --check    exits non-zero when 🔣️.json is stale
"""
import importlib.util
from pathlib import Path
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json")
TARGET = os.path.join(HERE, "🔣️.json")
FIXTURE_UPDATE_HELPER = next(parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py" for parent in Path(__file__).resolve().parents if (parent / "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py").is_file())
FIXTURE_UPDATE_SPEC = importlib.util.spec_from_file_location("fixture_update", FIXTURE_UPDATE_HELPER)
fixture_update = importlib.util.module_from_spec(FIXTURE_UPDATE_SPEC)
FIXTURE_UPDATE_SPEC.loader.exec_module(fixture_update)
PROTOCOL = json.load(open(SCHEMA, encoding="utf-8"))["definitions"]["Protocol"]["const"]
POLICY = {
    "floorBasisPoints": 2000,
    "floorMinimumMegabytes": 1536,
    "floorMaximumMegabytes": 4096,
    "budgetBasisPoints": 10000,
    "interactiveReserveBasisPoints": 2500,
    "interactiveReserveMinimumMegabytes": 2048,
    "interactiveReserveMaximumMegabytes": 8192,
}


def floor_of(total):
    return min(total, max(POLICY["floorMinimumMegabytes"], min(POLICY["floorMaximumMegabytes"], total * POLICY["floorBasisPoints"] // 10000)))


def reserve_of(total):
    return max(POLICY["interactiveReserveMinimumMegabytes"], min(POLICY["interactiveReserveMaximumMegabytes"], total * POLICY["interactiveReserveBasisPoints"] // 10000))


def decide(total, available, grants, queue):
    """queue: list of (class, megabytes) in arrival order; returns one outcome per entry, in that order."""
    floor = floor_of(total)
    cap = max(0, total - floor)
    managed = sum(grants)
    share = max(0, cap - max(max(0, total - available - managed), reserve_of(total)))
    room_observed = available - floor
    room_budget = share * POLICY["budgetBasisPoints"] // 10000 - managed
    drained = min(min(available + managed, total) - floor, share * POLICY["budgetBasisPoints"] // 10000)
    wide = cap * POLICY["budgetBasisPoints"] // 10000
    limit = max(0, cap - reserve_of(total)) * POLICY["budgetBasisPoints"] // 10000
    order = PROTOCOL["priorityOrder"]
    classes = PROTOCOL["classes"]
    served = sorted(range(len(queue)), key=lambda index: (order[queue[index][0]], index))
    held = {}
    taken = 0
    out = [None] * len(queue)
    for index in served:
        name, megabytes = queue[index]
        need = min(megabytes, cap)
        if name in held and need > drained - held[name] - taken:
            out[index] = "queue-order"
        elif megabytes > limit:
            out[index] = "memory"
        elif need <= room_observed and need <= room_budget:
            room_observed -= need
            room_budget -= need
            if name == "lent":
                taken += need
            out[index] = "admit"
        else:
            out[index] = "memory"
        if out[index] != "admit" and megabytes <= wide:
            for victim in classes[name]["holdsBack"]:
                held[victim] = held.get(victim, 0) + need
    return out


LOCALS = (
    [],
    [("background", 5120)],
    [("background", 6555)],
    [("background", 4587)],
    [("batch", 5120)],
    [("batch", 6555)],
    [("interactive", 5120)],
    [("background", 20000)],
    [("background", 1536)],
    [("background", 5120), ("batch", 1536)],
    [("background", 5120), ("background", 4587)],
    [("background", 5120), ("speculative", 512)],
    [("batch", 5120), ("speculative", 512)],
)
LENTS = ([256], [256, 256, 256], [2048], [256, 4096])


def build():
    rows = []
    for total in (16384, 32768):
        for available in (3000, 5200, 7800, 9000, 14000):
            for grants in ([], [3000], [3000, 3000]):
                if available + sum(grants) > total:
                    continue
                for locals_ in LOCALS:
                    for lents in LENTS:
                        queue = locals_ + [("lent", megabytes) for megabytes in lents]
                        outcome = decide(total, available, grants, queue)
                        rows.append({"totalMegabytes": total, "availableMegabytes": available, "grants": grants, "locals": [list(row) for row in locals_], "lents": lents, "local": outcome[: len(locals_)], "lent": outcome[len(locals_):]})
    return {"policy": POLICY, "cases": rows}


if __name__ == "__main__":
    fixture_update.expect_fixture(TARGET, json.dumps(build(), ensure_ascii=False, indent=1) + "\n")
