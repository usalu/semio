"""🪁️ Independent Python oracle (standard library only) of the backfill horizon in host admission. Contract modelled, not the implementation. A head of the line that does not fit and fits the host once everything ended reserves strictly from `bypassMilliseconds` (no measured waits: the backfill bound is `bypassMilliseconds`) until it waited `starvedMilliseconds`. During that reservation a request that fits the room right now still runs ahead of it when it cannot delay it: the head starts at the first moment the running grants of learned duration have freed what it lacks (a grant is expected to end after the rest of its duration, a grant past its duration after half of it more; grants without a duration free nothing, so a head that only they free has no start); the request must have a learned duration and end, with the margin of `wait.backfill`, before that moment; and what ran ahead since the head arrived stays within `maximumBasisPoints` of the memory the host could give out once everything ended. The memory ledger is the one of a settled host: every grant counts what it holds. `python3 🐍️.py` prints, per unit case, the verdict and the start of the head, and per scenario the ids of the requests admitted ahead of the head and whether the head runs."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]


COLD = {"assumedDurationMilliseconds", "unlearnedElapsedBasisPoints", "coldDelayMilliseconds"}


def remaining(rule, grant):
    if grant.get("durationMilliseconds") is None:
        if rule.get("assumedDurationMilliseconds") is None:
            return None
        elapsed = grant["ageMilliseconds"] * rule.get("unlearnedElapsedBasisPoints", 10000) // 10000
        return max(rule["assumedDurationMilliseconds"], elapsed) - grant["ageMilliseconds"]
    if grant["ageMilliseconds"] < grant["durationMilliseconds"]:
        return grant["durationMilliseconds"] - grant["ageMilliseconds"]
    return grant["durationMilliseconds"] * rule["overdueBasisPoints"] // 10000


def head_start(rule, need, spare, running):
    lacking = need - spare
    if lacking <= 0:
        return 0
    ends = sorted({time for time in (remaining(rule, grant) for grant in running) if time is not None})
    for moment in ends:
        freed = sum(grant["megabytes"] for grant in running if remaining(rule, grant) is not None and remaining(rule, grant) <= moment)
        if freed >= lacking:
            return moment
    return None


def verdict(rule, facts):
    start = head_start(rule, facts["needMegabytes"], facts["spareMegabytes"], facts["running"])

    def refuse(reason):
        return {"admit": False, "reason": reason, "headStartMilliseconds": start, "coldChargeMilliseconds": 0}

    def admit(reason, charge):
        return {"admit": True, "reason": reason, "headStartMilliseconds": start, "coldChargeMilliseconds": charge}

    if facts["needMegabytes"] - facts["spareMegabytes"] <= 0:
        return refuse("head-fits")
    if facts["backfilledMegabytes"] + facts["candidateMegabytes"] > facts["drainedMegabytes"] * rule["maximumBasisPoints"] // 10000:
        return refuse("bound")
    learned = facts.get("candidateDurationMilliseconds")
    duration = learned if learned is not None else facts.get("candidatePriorMilliseconds", rule.get("assumedDurationMilliseconds"))
    if duration is None:
        return refuse("unknown-duration")
    if start is None:
        return refuse("unknown-head")
    if learned is not None:
        return refuse("overlap") if duration * (10000 + rule["horizonMarginBasisPoints"]) > start * 10000 else admit("horizon", 0)
    stretched = -(-duration * (10000 + rule["horizonMarginBasisPoints"]) // 10000)
    charge = max(0, stretched - start)
    if charge == 0:
        return admit("horizon", 0)
    if "coldDelayMilliseconds" not in rule or (facts.get("coldAhead", 0) + 1) * charge > rule["coldDelayMilliseconds"]:
        return refuse("cold-limit")
    return admit("cold", charge)


def scenario(case):
    mem, wait = POLICY["memory"], POLICY["wait"]
    rule = dict(wait["backfill"])
    if "backfillMaximumBasisPoints" in case:
        rule["maximumBasisPoints"] = case["backfillMaximumBasisPoints"]
    total, available = FIX["totalMegabytes"], case.get("availableMegabytes", FIX["availableMegabytes"])
    grants = list(case.get("grants", FIX["grants"]))
    if "released" in case:
        gone = grants.pop(case["released"])
        available += gone["observed"]
    head = FIX["headMegabytes"]
    held = sum(row["observed"] for row in grants)
    ramping = lambda row: row["ageSeconds"] * 1000 < mem["rampMilliseconds"]
    freed = lambda row: row["reserved"] if ramping(row) else row["observed"]
    committed = sum(freed(row) for row in grants)
    floor = min(total, max(mem["floorMinimumMegabytes"], min(mem["floorMaximumMegabytes"], total * mem["floorBasisPoints"] // 10000)))
    reserve = min(total, max(mem["interactiveReserveMinimumMegabytes"], min(mem["interactiveReserveMaximumMegabytes"], total * mem["interactiveReserveBasisPoints"] // 10000)))
    unmanaged = max(max(0, total - available - held), reserve)
    share = (total - floor) - unmanaged
    free = min(available - floor - (committed - held), share * mem["budgetBasisPoints"] // 10000 - committed)
    drained = min(min(available + held, total) - floor, share * mem["budgetBasisPoints"] // 10000)
    waited = case["headWaitedSeconds"] * 1000
    if head <= free:
        return {"ahead": [], "head": True}
    drains = head <= drained
    spare0 = free
    running = [{"megabytes": freed(row), "ageMilliseconds": row["ageSeconds"] * 1000, "durationMilliseconds": row["durationSeconds"] * 1000} for row in grants]
    ahead, admitted, cold = [], 0, 0
    for index, request in enumerate(case["stream"]):
        need = request["megabytes"]
        if need > free:
            continue
        if drains and waited >= wait["bypassMilliseconds"]:
            if waited < wait["starvedMilliseconds"]:
                if "withoutHorizon" in case:
                    continue
                facts = {"needMegabytes": head, "spareMegabytes": spare0, "drainedMegabytes": drained, "backfilledMegabytes": admitted, "candidateMegabytes": need, "coldAhead": cold, "running": running}
                if "durationSeconds" in request:
                    facts["candidateDurationMilliseconds"] = request["durationSeconds"] * 1000
                if not verdict(rule, facts)["admit"]:
                    continue
            elif need > drained - head - admitted:
                continue
        ahead.append(index)
        cold += 0 if "durationSeconds" in request else 1
        free -= need
        admitted += need
    return {"ahead": ahead, "head": False}


if __name__ == "__main__":
    rule = POLICY["wait"]["backfill"]
    print(json.dumps({"unit": [verdict({k: v for k, v in rule.items() if not (case.get("withoutCold") and k in COLD)}, case["facts"]) for case in FIX["unit"]], "scenarios": [scenario(case) for case in FIX["scenarios"]]}))
