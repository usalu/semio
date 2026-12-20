#!/usr/bin/env python3
"""🛠️ Independent oracle of the install class of host admission (standard library only, Python 3.9 compatible). It restates the contract from the schema (`Request.install`, `Policy.memory`, `Policy.wait`) and the design notes, and shares no code with the TypeScript or Rust evaluators.

Contract modelled:
1. The install request (the single-flight rebuild of the repo binary) has the priority `top`: it heads the line and is never overtaken; an ordinary request only starts beside what the head needs.
2. For the install request the memory that the live grants reserved but do not hold yet (unobserved, still ramping) is reclaimable: it counts as free for the install request alone; once the install request started, the loan is returned and later requests see the room without it.
3. Ordinary requests: the room is the host's available memory above the floor less the unrealized reservations, and the budget share (the machine above the floor less the larger of the unmanaged memory and the interactive reserve, times the budget share) less what the grants are committed to. The unmanaged memory is the machine's used memory beyond what the live grants hold, an unobserved grant counted by its reservation. A request starts when it fits both; the waiters go in order top, aged class (a batch request that waited `agingMilliseconds` is interactive), arrival.
4. Head of the line: the oldest waiter that waited `headOfLineMilliseconds` holds the line while it can be served once everything ran down (it fits the room the machine has without our grants) or has not aged yet; later requests start only if they fit beside what the head needs. A holder that waited the bypass time and has not aged blocks every later request (it reserves when it can never fit: later requests only while nothing runs).
Domain: single-job `command` requests, grants younger than the ramp time with nothing observed, normal pressure.

usage: python3 -I 🐍️.py <policy.json>   prints a JSON list of the started request ids per fixture case"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def clamp(value, low, high):
    return max(low, min(high, value))


def solve(policy, case):
    memory, wait = policy["memory"], policy["wait"]
    total = FIXTURE["totalMegabytes"]
    available = case["availableMegabytes"]
    floor = min(total, clamp(total * memory["floorBasisPoints"] // 10000, memory["floorMinimumMegabytes"], memory["floorMaximumMegabytes"]))
    cap = max(0, total - floor)
    reserve = min(total, clamp(total * memory["interactiveReserveBasisPoints"] // 10000, memory["interactiveReserveMinimumMegabytes"], memory["interactiveReserveMaximumMegabytes"]))
    held = sum(grant["reservedMegabytes"] for grant in case["grants"])
    unmanaged = max(0, total - available - held)
    share = max(0, cap - max(unmanaged, reserve))
    budget_total = share * memory["budgetBasisPoints"] // 10000
    room_observed = available - floor - held
    room_budget = budget_total - held
    reclaim = sum(grant["reservedMegabytes"] for grant in case["grants"] if not grant.get("footprintUnknown"))
    drained_room = min(available, total) - floor
    drained_budget = budget_total

    def waited(waiter):
        return waiter["waitedSeconds"] * 1000

    def need(waiter):
        return min(waiter["megabytes"], cap)

    ordered = sorted(case["waiters"], key=lambda w: (0 if w.get("install") else 1, 0 if waited(w) >= wait["agingMilliseconds"] else 1, -waited(w), w["id"]))
    tops = [w for w in ordered if w.get("install")]
    heads = [w for w in ordered if not w.get("install") and waited(w) >= wait["headOfLineMilliseconds"]]
    head = tops[0] if tops else (max(heads, key=waited) if heads else None)
    line = head is not None and (bool(head.get("install")) or need(head) <= min(drained_room, drained_budget) or waited(head) < wait["agingMilliseconds"])
    started, blocked, reserved = [], False, False
    for waiter in ordered:
        install = bool(waiter.get("install"))
        free_observed = room_observed + (reclaim if install else 0)
        free_budget = room_budget + (reclaim if install else 0)
        if blocked or (reserved and (held > 0 or started)):
            continue
        behind_head = head is not None and waiter is not head and not install and (bool(head.get("install")) or waited(waiter) < waited(head))
        beside = line and behind_head and head["id"] not in started
        if beside and not (need(waiter) + need(head) <= free_observed and need(waiter) + need(head) <= free_budget):
            continue
        if need(waiter) <= free_observed and need(waiter) <= free_budget:
            started.append(waiter["id"])
            room_observed = free_observed - (reclaim if install else 0) - need(waiter)
            room_budget = free_budget - (reclaim if install else 0) - need(waiter)
            continue
        drains = need(waiter) <= min(drained_room, drained_budget)
        if waited(waiter) >= wait["bypassMilliseconds"] and waited(waiter) < wait["agingMilliseconds"]:
            if drains:
                blocked = True
            else:
                reserved = True
    return sorted(started)


if __name__ == "__main__":
    policy = json.load(open(sys.argv[1], encoding="utf8"))["hostCapacity"]
    print(json.dumps([solve(policy, case) for case in FIXTURE["cases"]]))
