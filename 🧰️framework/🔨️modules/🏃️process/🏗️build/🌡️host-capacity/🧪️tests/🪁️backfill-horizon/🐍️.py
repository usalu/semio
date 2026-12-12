"""🪁️ Independent Python oracle (standard library only) of the backfill horizon in host admission. Contract modelled, not the implementation. A head of the line that does not fit and fits the host once everything ended reserves strictly from `bypassMilliseconds` (no measured waits: the backfill bound is `bypassMilliseconds`) until it waited `starvedMilliseconds`. During that reservation a request that fits the room right now still runs ahead of it when it cannot delay it: the head starts at the first moment the running grants of learned duration have freed what it lacks (a grant is expected to end after the rest of its duration, a grant past its duration after half of it more; grants without a duration free nothing, so a head that only they free has no start); the request must have a learned duration and end, with the margin of `wait.backfill`, before that moment; and what ran ahead since the head arrived stays within `maximumBasisPoints` of the memory the host could give out once everything ended. The memory ledger is the one of a settled host: every grant counts what it holds. `python3 🐍️.py` prints, per unit case, the verdict and the start of the head, and per scenario the ids of the requests admitted ahead of the head and whether the head runs."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]


def remaining(rule, grant):
    if grant.get("durationMilliseconds") is None:
        return None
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
    if facts["needMegabytes"] - facts["spareMegabytes"] <= 0:
        return {"admit": False, "reason": "head-fits", "headStartMilliseconds": start}
    if facts["backfilledMegabytes"] + facts["candidateMegabytes"] > facts["drainedMegabytes"] * rule["maximumBasisPoints"] // 10000:
        return {"admit": False, "reason": "bound", "headStartMilliseconds": start}
    duration = facts.get("candidateDurationMilliseconds")
    if duration is None:
        return {"admit": False, "reason": "unknown-duration", "headStartMilliseconds": start}
    if start is None:
        return {"admit": False, "reason": "unknown-head", "headStartMilliseconds": start}
    if duration * (10000 + rule["horizonMarginBasisPoints"]) > start * 10000:
        return {"admit": False, "reason": "overlap", "headStartMilliseconds": start}
    return {"admit": True, "reason": "horizon", "headStartMilliseconds": start}


def scenario(case):
    mem, wait = POLICY["memory"], POLICY["wait"]
    rule = dict(wait["backfill"])
    if "backfillMaximumBasisPoints" in case:
        rule["maximumBasisPoints"] = case["backfillMaximumBasisPoints"]
    total, available = FIX["totalMegabytes"], FIX["availableMegabytes"]
    grants = list(FIX["grants"])
    if "released" in case:
        gone = grants.pop(case["released"])
        available += gone["observed"]
    head = FIX["headMegabytes"]
    held = sum(row["observed"] for row in grants)
    floor = min(total, max(mem["floorMinimumMegabytes"], min(mem["floorMaximumMegabytes"], total * mem["floorBasisPoints"] // 10000)))
    reserve = min(total, max(mem["interactiveReserveMinimumMegabytes"], min(mem["interactiveReserveMaximumMegabytes"], total * mem["interactiveReserveBasisPoints"] // 10000)))
    unmanaged = max(max(0, total - available - held), reserve)
    share = (total - floor) - unmanaged
    free = min(available - floor, share * mem["budgetBasisPoints"] // 10000 - held)
    drained = min(min(available + held, total) - floor, share * mem["budgetBasisPoints"] // 10000)
    waited = case["headWaitedSeconds"] * 1000
    if head <= free:
        return {"ahead": [], "head": True}
    drains = head <= drained
    spare0 = free
    running = [{"megabytes": row["observed"], "ageMilliseconds": row["ageSeconds"] * 1000, "durationMilliseconds": row["durationSeconds"] * 1000} for row in grants]
    ahead, admitted = [], 0
    for index, request in enumerate(case["stream"]):
        need = request["megabytes"]
        if need > free:
            continue
        if drains and waited >= wait["bypassMilliseconds"]:
            if waited < wait["starvedMilliseconds"]:
                if "withoutHorizon" in case:
                    continue
                facts = {"needMegabytes": head, "spareMegabytes": spare0, "drainedMegabytes": drained, "backfilledMegabytes": admitted, "candidateMegabytes": need, "running": running}
                if "durationSeconds" in request:
                    facts["candidateDurationMilliseconds"] = request["durationSeconds"] * 1000
                if not verdict(rule, facts)["admit"]:
                    continue
            elif need > drained - head - admitted:
                continue
        ahead.append(index)
        free -= need
        admitted += need
    return {"ahead": ahead, "head": False}


if __name__ == "__main__":
    rule = POLICY["wait"]["backfill"]
    print(json.dumps({"unit": [verdict(rule, case["facts"]) for case in FIX["unit"]], "scenarios": [scenario(case) for case in FIX["scenarios"]]}))
