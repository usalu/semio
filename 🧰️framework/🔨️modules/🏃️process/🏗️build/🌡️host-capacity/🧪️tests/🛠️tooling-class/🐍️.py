"""🛠️ Independent Python oracle (standard library only) of the `tooling` class of the host capacity queue: a waiting tooling publication is never queued behind the older head of the line, whatever class the head is of and however much it asks; it waits only for memory. One host, one aged head of the line (a request of an ordinary class that asks for `head` MB and waited past the aging time) and one later tooling request: the oracle answers `admit` when the tooling need fits the room the host has (available - floor, within the budget share) and `memory` otherwise, and answers for the head the same room test.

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
POLICY = {"floorBasisPoints": 2000, "floorMinimumMegabytes": 1536, "floorMaximumMegabytes": 4096, "budgetBasisPoints": 10000, "interactiveReserveBasisPoints": 2500, "interactiveReserveMinimumMegabytes": 2048, "interactiveReserveMaximumMegabytes": 8192}


def floor_of(total):
    return min(total, max(POLICY["floorMinimumMegabytes"], min(POLICY["floorMaximumMegabytes"], total * POLICY["floorBasisPoints"] // 10000)))


def reserve_of(total):
    return max(POLICY["interactiveReserveMinimumMegabytes"], min(POLICY["interactiveReserveMaximumMegabytes"], total * POLICY["interactiveReserveBasisPoints"] // 10000))


def room_of(total, available, grants):
    floor = floor_of(total)
    cap = max(0, total - floor)
    managed = sum(grants)
    share = max(0, cap - max(max(0, total - available - managed), reserve_of(total)))
    return min(available - floor, share * POLICY["budgetBasisPoints"] // 10000 - managed), cap


def tooling(total, available, grants, need):
    room, cap = room_of(total, available, grants)
    return "admit" if min(need, cap) <= room else "memory"


def build():
    assert PROTOCOL["classes"]["tooling"]["outranksLine"] is True
    assert PROTOCOL["priorityOrder"]["tooling"] < PROTOCOL["priorityOrder"]["batch"]
    rows = []
    for total in (16384, 32768):
        for available in (3000, 5200, 7800, 9000, 14000, 20000):
            for grants in ([], [3000], [3000, 3000], [6000]):
                if available + sum(grants) > total:
                    continue
                for head in (4096, 8637, 20000):
                    for head_class in ("batch", "interactive"):
                        for need in (1024, 2048, 4435):
                            rows.append({"totalMegabytes": total, "availableMegabytes": available, "grants": grants, "head": head, "headClass": head_class, "need": need, "tooling": tooling(total, available, grants, need)})
    return {"policy": POLICY, "cases": rows}


if __name__ == "__main__":
    fixture_update.expect_fixture(TARGET, json.dumps(build(), ensure_ascii=False, indent=1) + "\n")
