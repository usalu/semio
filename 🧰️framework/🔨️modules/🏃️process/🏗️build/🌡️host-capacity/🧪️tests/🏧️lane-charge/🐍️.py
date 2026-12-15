"""🏧️ Independent Python oracle (standard library only) of the lane budget charge. Contract modelled, not the implementation: a running grant is charged to its lane what the host gate charges it, never the memory it declared. A retaining grant that has not settled (admitted or resumed less than `settledAfterMilliseconds` ago) or has no measurement above zero is charged its reservation; once settled it is charged the smaller of its reservation and the larger of `retainedKeepBasisPoints` of what it observes and what it observes plus `retainedKeepMegabytes`, never less than what it observes. A grant that does not retain is charged its reservation while it ramps (`rampMilliseconds`, never less than it observes) and unobserved, otherwise what it observes. The general lane has the budget less the interactive reserve and everything charged, and admits when that room covers the need, grants the wish up to the room."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
MEMORY = FIX["memory"]


def charge(grant):
    age = grant["ageSeconds"] * 1000
    observed = grant["observed"]
    seen = observed if observed is not None else 0
    settled = age >= MEMORY["settledAfterMilliseconds"] and seen > 0
    if grant["retain"]:
        if not settled:
            return max(grant["reserved"], seen)
        keep = max(math.ceil(seen * MEMORY["retainedKeepBasisPoints"] / 10000), seen + MEMORY["retainedKeepMegabytes"])
        return max(seen, min(grant["reserved"], keep))
    if observed is None:
        return grant["reserved"]
    if age < MEMORY["rampMilliseconds"]:
        return max(grant["reserved"], seen)
    return observed


def play(case):
    charged = {grant["id"]: charge(grant) for grant in case["grants"]}
    room = max(0, FIX["budgetMegabytes"] - FIX["interactiveReserveMegabytes"] - sum(charged.values()))
    declared = max(0, FIX["budgetMegabytes"] - FIX["interactiveReserveMegabytes"] - sum(grant["reserved"] for grant in case["grants"]))
    admit = room >= case["need"]
    return {
        "charged": charged,
        "room": room,
        "verdict": "admit" if admit else "wait",
        "reason": "fits" if admit else "no-room",
        "grantMegabytes": min(max(case["wanted"], case["need"]), room) if admit else 0,
        "declaredVerdict": "admit" if declared >= case["need"] else "wait",
    }


print(json.dumps([play(case) for case in FIX["cases"]]))
