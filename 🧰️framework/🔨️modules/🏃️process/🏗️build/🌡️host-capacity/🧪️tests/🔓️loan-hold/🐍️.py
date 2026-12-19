#!/usr/bin/env python3
"""🔓️ Independent oracle of the loan hold of the light lane: a running `lane-loan` borrower never parks the follow-up of its own process (which is paid from the borrower's grant: admitted by the lane only while the part of the reservation the borrower does not hold yet covers it, never from the host memory beside it) and parks the small requests of other processes for at most `wait.agingMilliseconds`. It shares no code with the TypeScript or Rust evaluators (standard library only, Python 3.9 compatible): from the fixture and the shipped policy it derives, per waiter, `light-lane` (admitted by the lane), `queue-order` (parked behind the loan), `admit` or `wait` (decided by the memory that is left: the request's least need within the memory above the floor that the borrower's reservation does not hold).

usage: python3 -I 🐍️.py   prints a JSON list (per case) of lists (per waiter) of the expected category."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
POLICY = json.load(open(os.path.join(HERE, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf8"))["hostCapacity"]


def least(waiter):
    fixed = waiter["megabytes"]
    return min(waiter.get("minimumMegabytes", fixed), fixed)


def solve(case):
    memory, lane, wait = POLICY["memory"], POLICY["lightLane"], POLICY["wait"]
    total, borrower = FIXTURE["totalMegabytes"], dict(FIXTURE["borrower"], **case.get("borrower", {}))
    available = case.get("availableMegabytes", FIXTURE["availableMegabytes"])
    floor = max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], total * memory["floorBasisPoints"] // 10000))
    reserve = max(memory["interactiveReserveMinimumMegabytes"], min(memory["interactiveReserveMaximumMegabytes"], total * memory["interactiveReserveBasisPoints"] // 10000))
    size = min(lane["megabytes"], total * lane["scaleBasisPoints"] // 10000) if case.get("scaled") else lane["megabytes"]
    room = min(size, max(0, total - floor - reserve - borrower["reservedMegabytes"]))
    cover = max(0, borrower["reservedMegabytes"] - borrower["observedMegabytes"])
    spare = available - floor - borrower["reservedMegabytes"]
    taken, paid, answer = 0, 0, {}
    small = sorted((w for w in case["waiters"] if least(w) <= lane["maximumRequestMegabytes"]), key=lambda w: (-w["waitedSeconds"], w["id"]))
    for waiter in small:
        own = waiter["pid"] == borrower["pid"]
        if (not case["loan"] or own and paid + least(waiter) <= cover) and taken + least(waiter) <= room:
            taken += least(waiter)
            paid += least(waiter) if own else 0
            answer[waiter["id"]] = "light-lane"
        elif case["loan"] and not own and waiter["waitedSeconds"] * 1000 < wait["agingMilliseconds"]:
            answer[waiter["id"]] = "queue-order"
    for waiter in case["waiters"]:
        answer.setdefault(waiter["id"], "admit" if least(waiter) <= spare else "wait")
    return [answer[waiter["id"]] for waiter in case["waiters"]]


if __name__ == "__main__":
    print(json.dumps([solve(case) for case in FIXTURE["cases"]]))
