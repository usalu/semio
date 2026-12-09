"""🐍️ Independent Python oracle (standard library only) of the charge of a settled graph plan in host admission: the charge converges within 120 s after a 60 s warm-up to what the plan holds (never under 80 % of its peak) plus the larger of 256 MB and 15 % of the slack, without a deviation term; the headroom is the smaller of the available room and the budget room."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]
MEMORY = POLICY["memory"]
ELASTIC = MEMORY["elastic"]


def charge(plan, observed, age_ms):
    reserved = plan["reservedMegabytes"]
    if age_ms < ELASTIC["warmupMilliseconds"]:
        return reserved
    kept = max(observed, math.ceil(plan["peakMegabytes"] * ELASTIC["planPeakKeepBasisPoints"] / 10000))
    margin = max(ELASTIC["marginMinimumMegabytes"], math.ceil(max(0, reserved - kept) * ELASTIC["classKeepBasisPoints"] / 10000))
    target = min(reserved, kept + margin)
    elapsed = min(age_ms - ELASTIC["warmupMilliseconds"], ELASTIC["convergeMilliseconds"])
    return reserved - (reserved - target) * elapsed // ELASTIC["convergeMilliseconds"]


def run():
    total = FIX["totalMegabytes"]
    floor = min(MEMORY["floorMaximumMegabytes"], max(MEMORY["floorMinimumMegabytes"], total * MEMORY["floorBasisPoints"] // 10000))
    reserve = min(MEMORY["interactiveReserveMaximumMegabytes"], max(MEMORY["interactiveReserveMinimumMegabytes"], total * MEMORY["interactiveReserveBasisPoints"] // 10000))
    out = []
    for case in FIX["cases"]:
        observed = case["observedMegabytes"]
        value = charge(FIX["plan"], observed, case["ageSeconds"] * 1000)
        unrealized = max(0, value - observed)
        committed = max(value, observed)
        unmanaged = max(reserve, case["foreignMegabytes"])
        share = max(0, total - floor - unmanaged)
        headroom = min(case["availableMegabytes"] - floor - unrealized, share * MEMORY["budgetBasisPoints"] // 10000 - committed)
        out.append({"name": case["name"], "charge": value, "unrealizedMegabytes": unrealized, "headroomMegabytes": headroom, "probe": "admit" if case["probe"] <= headroom else "wait"})
    return out


print(json.dumps(run()))
