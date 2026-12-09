"""🪂️ Independent Python oracle (standard library only) of the backfill allowance of host admission. Contract modelled, not the implementation: a head of the line that does not fit holds the line once it waited `bypassMilliseconds`; a later request that fits the room now runs ahead of it only when it is expected to end (its learned duration, else the assumed one, stretched by the backfill margin) within the allowance and the head waited less than the freeze bound; from the freeze on nothing runs ahead and the memory drains toward the head. A head that fits runs and the requests behind it are judged against what it left. Printed as JSON: per case the ids that run ahead (`later<i>`) and whether the head runs."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
P = FIX["policy"]


def stretched(seconds):
    return math.ceil(seconds * 1000 * (10000 + P["marginBasisPoints"]) / 10000)


def allowed(expected_seconds, head_waited_ms):
    expected = P["assumedMilliseconds"] / 1000 if expected_seconds is None else expected_seconds
    return head_waited_ms < P["freezeMilliseconds"] and stretched(expected) <= P["allowanceMilliseconds"]


def run(case):
    free, waited = case["spareMegabytes"], case["headWaitedSeconds"] * 1000
    head = case["headMegabytes"]
    head_runs = head <= free
    if head_runs:
        free -= head
    ahead = []
    for index, item in enumerate(case["stream"]):
        need = item["megabytes"]
        if need > free:
            continue
        if head_runs or waited < P["bypassMilliseconds"] or allowed(item.get("expectedSeconds"), waited):
            ahead.append(index)
            free -= need
    return {"ahead": ahead, "head": head_runs}


FAR_BASIS_POINTS, FAR_MILLISECONDS = 7500, 300000


def run_observed(case, allowance):
    """The same scene under the shipped policy (`allowance`) or without the allowance fields: a head that cannot start holds the line; a later request that fits runs ahead when the allowance admits it (any head, far or near, while the head waited less than the freeze) or, in either policy, when the head is far (spare under `FAR_BASIS_POINTS` of it), waited at least `FAR_MILLISECONDS` and the drain still covers the head and the request (the far-head yield)."""
    free, waited, head = case["spareMegabytes"], case["headWaitedSeconds"] * 1000, case["headMegabytes"]
    reach = free + sum(FIX["asObserved"]["grants"])
    far = free * 10000 < head * FAR_BASIS_POINTS and waited >= FAR_MILLISECONDS
    ahead, taken = [], 0
    for index, item in enumerate(case["stream"]):
        need = item["megabytes"]
        if need > free:
            continue
        if waited < P["bypassMilliseconds"] or (allowance and allowed(item.get("expectedSeconds"), waited)) or (far and need <= reach - head - taken):
            ahead.append(index)
            free -= need
            taken += need
    return {"ahead": ahead, "head": False}


if __name__ == "__main__":
    print(json.dumps({"cases": [run(case) for case in FIX["cases"]], "observed": [{"allowance": run_observed(case, True), "classic": run_observed(case, False)} for case in FIX["asObserved"]["cases"]]}))
