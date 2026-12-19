"""🧗️ Independent Python oracle (standard library only) of the class ladder of host admission. Contract modelled, not the implementation. Four classes (critical, interactive, batch, speculative) are served in that order; a speculative request runs only beside what every other class waits for; a heavy request (its whole need above `wait.heavyBasisPoints` of the bookable memory) is never admitted while another heavy grant runs or was admitted in the same round; a waiting critical or interactive request that waited `wait.classPreempt.afterMilliseconds` takes speculative grants back, youngest first, cancelling for memory and pausing for cores; a resident service that declared `servingSinceMs` is charged what it measurably holds plus the serving headroom once the build is over. `python3 🐍️.py` prints the verdicts of every case of the fixture."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
BUILD = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))
POLICY = BUILD["hostCapacity"]
LADDER = {"critical": "top", "interactive": "interactive", "batch": "batch", "speculative": "speculative"}
RANK = {"critical": 0, "interactive": 1, "batch": 2, "speculative": 4}


def ladder_class(priority):
    for name, wire in LADDER.items():
        if wire == priority:
            return name
    return None


def preempt(rule, facts):
    if rule is None:
        return {"kind": "none", "reason": "disabled"}
    if facts["class"] not in ("critical", "interactive"):
        return {"kind": "none", "reason": "class"}
    if facts["waitedMilliseconds"] < rule["afterMilliseconds"]:
        return {"kind": "none", "reason": "young"}
    memory = max(0, facts["needMegabytes"] - facts["spareMegabytes"])
    cores = max(0, facts["missingCores"])
    if memory == 0 and cores == 0:
        return {"kind": "none", "reason": "fits"}
    pool = [g for g in facts["grants"] if g["class"] == "speculative"]
    pool.sort(key=lambda g: (-g["admittedAtMs"], g["id"]))
    victims = []
    for g in pool:
        if memory == 0 and cores == 0:
            break
        if len(victims) >= rule["victimLimit"]:
            break
        if memory == 0 and (g["paused"] or g["cpu"] == 0):
            continue
        if memory > 0 or not g["pausable"]:
            action, freed_mb = "cancel", g["chargedMegabytes"]
        else:
            action, freed_mb = "pause", 0
        freed_cores = 0 if g["paused"] else g["cpu"]
        victims.append({"id": g["id"], "action": action, "releasedMegabytes": freed_mb, "releasedCores": freed_cores})
        memory = max(0, memory - freed_mb)
        cores = max(0, cores - freed_cores)
    if memory > 0 or cores > 0:
        return {"kind": "none", "reason": "short"}
    return {"kind": "preempt", "victims": victims, "releasedMegabytes": sum(v["releasedMegabytes"] for v in victims), "releasedCores": sum(v["releasedCores"] for v in victims)}


def resume(rule, facts):
    if facts["served"]:
        return {"resume": True, "reason": "served"}
    if facts["pausedMilliseconds"] >= rule["pauseMaximumMilliseconds"]:
        return {"resume": True, "reason": "limit"}
    return {"resume": False, "reason": "holding"}


def serving_charge(rule, grant):
    reserved = grant["reserved"]
    observed = grant.get("observed")
    since = grant.get("servingSinceMs")
    if since is None or "rebuildBookedAtMs" in grant or observed is None or grant["nowMs"] - since < rule["afterMilliseconds"]:
        return reserved
    held = -(-observed * rule["keepBasisPoints"] // 10000)
    return min(reserved, max(rule["keepMegabytes"], held))


def bookable(total):
    mem = POLICY["memory"]
    floor = min(total, max(mem["floorMinimumMegabytes"], min(mem["floorMaximumMegabytes"], total * mem["floorBasisPoints"] // 10000)))
    return floor, total - floor


def heavy(cap, case):
    share = POLICY["wait"].get("heavyBasisPoints")
    request = case["request"]
    if share is None or request.get("priority") == "lent" or request.get("operation") == "graph-plan" or case.get("upgrade") or str(request.get("label", "")).startswith("unit-growth:"):
        return False
    whole = min(request["fixed"] + request["preferredJobs"] * request["perJob"], cap)
    limit = cap * POLICY["memory"]["budgetBasisPoints"] // 10000
    return whole <= case.get("reachable", float("inf")) and whole * 10000 > limit * share


def scenario(case):
    mem = POLICY["memory"]
    total, available = FIX["total"], case["available"]
    floor, cap = bookable(total)
    grants = case.get("grants", [])
    held = sum(g["observed"] for g in grants)
    reserve = min(total, max(mem["interactiveReserveMinimumMegabytes"], min(mem["interactiveReserveMaximumMegabytes"], total * mem["interactiveReserveBasisPoints"] // 10000)))
    unmanaged = max(max(0, total - available - held), reserve)
    share = cap - unmanaged
    budget = share * mem["budgetBasisPoints"] // 10000
    free = min(available - floor, budget - held)
    drained = min(min(available + held, total) - floor, budget)
    use_heavy = not case.get("withoutHeavy")
    heavy_grant = any(g.get("heavy") for g in grants)
    order = sorted(enumerate(case["waiters"]), key=lambda item: (RANK[item[1]["class"]], item[0]))
    out = {}
    local_waits, local_need, heavy_taken = False, 0, False
    for _, w in order:
        fixed, per = w["fixed"], w.get("perJob", 0)
        low, high = w.get("minimumJobs", 1), w.get("preferredJobs", 1)
        least = fixed + low * per
        is_heavy = use_heavy and heavy(cap, {"request": {"fixed": fixed, "preferredJobs": high, "perJob": per}, "reachable": drained})
        refused = None
        if w["class"] == "speculative" and local_waits and least > drained - local_need:
            refused = "queue-order"
        elif is_heavy and (heavy_taken or heavy_grant):
            refused = "queue-order"
        else:
            jobs = next((j for j in range(high, low - 1, -1) if fixed + j * per <= free), 0)
            if jobs:
                free -= fixed + jobs * per
                heavy_taken = heavy_taken or is_heavy
                out[w["id"]] = {"verdict": "admit", "jobs": jobs, "reservedMegabytes": fixed + jobs * per}
                continue
            refused = "memory"
            if w["class"] != "speculative":
                local_waits = True
                local_need += min(least, cap)
        out[w["id"]] = {"verdict": "wait", "reason": refused}
    return out


def victim_rank(row):
    name = row["priority"] or ("batch" if row["operation"] == "command" else "interactive")
    return -1 if name == "speculative" else 0 if name == "batch" else 1


if __name__ == "__main__":
    wait = POLICY["wait"]
    rule = wait.get("classPreempt")
    print(json.dumps({
        "classes": [ladder_class(row["priority"]) for row in FIX["classes"]],
        "preempt": [preempt(rule, row["facts"]) for row in FIX["preempt"]],
        "withoutRule": preempt(None, FIX["withoutRule"]["facts"]),
        "resume": [resume(rule, row["facts"]) for row in FIX["resume"]],
        "serving": [serving_charge(POLICY["memory"]["serving"], row["grant"]) for row in FIX["serving"]],
        "heavy": [heavy(row["cap"], row) for row in FIX["heavy"]],
        "victimRank": [victim_rank(row) for row in FIX["victimRank"]],
        "scenarios": [scenario(case) for case in FIX["scenarios"]],
    }))
