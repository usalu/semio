#!/usr/bin/env python3
"""📌️ Independent oracle of the top mark of host admission (standard library only, Python 3.9 compatible). It restates the contract of `repo scheduler prioritize` from the schema (`Request.priority` = `top`, `Policy.memory`) and not from the code.

Contract modelled:
1. A waiter named by a live mark (its id or label) has the class `top`: it is served first and, while it waits for memory and could ever fit the machine budget, no other request starts; the freed memory is kept for it.
2. A marked request whose least need exceeds the budget of the machine (`budgetBasisPoints` of the machine above the floor, less the larger of the unmanaged memory and the interactive reserve) can never start: it holds nothing back.
3. Exempt: a request that runs inside the grant of a running holder (`holder`: it draws from that grant, not from the machine) always starts.
4. The growth booking of a running grant (`growthOf`) is served before every waiting request, a marked one included, with the unobserved reservation of its parent counted as free and without the budget; only a marked growth that does not fit keeps the freed memory from the requests behind it.
5. Ordinary request: starts while its need fits the room (available above the floor less the reservations that are not resident yet) and the budget room, oldest first.
Domain: single-job `command` requests younger than the head-of-line wait, grants younger than the ramp time with nothing observed, normal pressure, no light lane.

usage: python3 -I 🐍️.py <policy.json>   prints a JSON list of the started request ids per fixture case"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def clamp(value, low, high):
    return max(low, min(high, value))


def solve(policy, case):
    memory = policy["memory"]
    total = FIXTURE["totalMegabytes"]
    available = case["availableMegabytes"]
    floor = min(total, clamp(total * memory["floorBasisPoints"] // 10000, memory["floorMinimumMegabytes"], memory["floorMaximumMegabytes"]))
    cap = max(0, total - floor)
    reserve = min(total, clamp(total * memory["interactiveReserveBasisPoints"] // 10000, memory["interactiveReserveMinimumMegabytes"], memory["interactiveReserveMaximumMegabytes"]))
    reservations = {grant["id"]: grant["reservedMegabytes"] for grant in FIXTURE["grants"]}
    held = sum(reservations.values())
    unmanaged = max(0, total - available - held)
    share = max(0, cap - max(unmanaged, reserve))
    budget_total = share * memory["budgetBasisPoints"] // 10000
    room_observed = available - floor - held
    room_budget = budget_total - held
    marks = set(case["marks"])

    def marked(waiter):
        return waiter["id"] in marks or waiter.get("label") in marks

    def need(waiter):
        return min(waiter["megabytes"], cap)

    ordered = sorted(case["waiters"], key=lambda w: (0 if w.get("growthOf") else 1, 0 if marked(w) else 1, -w["waitedSeconds"], w["id"]))
    started = []
    keeping = False
    for waiter in ordered:
        if waiter.get("holder") is not None:
            started.append(waiter["id"])
            continue
        if keeping and not waiter.get("growthOf"):
            continue
        if marked(waiter):
            if need(waiter) > budget_total:
                continue
            if need(waiter) <= room_observed and need(waiter) <= room_budget:
                started.append(waiter["id"])
                room_observed -= need(waiter)
                room_budget -= need(waiter)
            else:
                keeping = True
            continue
        growth = waiter.get("growthOf")
        free_observed = room_observed + (reservations[growth] if growth else 0)
        if need(waiter) <= free_observed and (growth or need(waiter) <= room_budget):
            started.append(waiter["id"])
            room_observed -= need(waiter)
            room_budget -= need(waiter)
    return sorted(started)


if __name__ == "__main__":
    policy = json.load(open(sys.argv[1], encoding="utf8"))["hostCapacity"]
    print(json.dumps([solve(policy, case) for case in FIXTURE["cases"]]))
