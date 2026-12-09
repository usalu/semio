"""📉️ Independent Python oracle (standard library only) of what a ramping grant that retains nothing is charged once it is idle or settled. Contract modelled, not the implementation: before `rampIdleAfterMilliseconds` the whole reservation is charged; afterwards a grant that uses less than `rampIdleObservedBasisPoints` of it (idle), or that ran `settledAfterMilliseconds` (settled), is charged the larger of its keep floor and `keepBasisPoints` of what it holds, never more than it reserved; the keep floor is `rampIdleKeepMegabytes`, or, for a class with a measured curve, what it holds plus the larger of `marginMinimumMegabytes` and `curveKeepBasisPoints` of what the curve still adds, never more than that constant; a grant whose measurements are known (a measured `peak`, at least `minimumObservations` heartbeats) and that ran `warmupMilliseconds` is also reclaimed after its peak (plateau): its charge converges linearly within `convergeMilliseconds` to what it holds plus the largest of `marginMinimumMegabytes`, `riseFactor` times its steepest recent `rise` and `curveKeepBasisPoints` of what the curve still adds, and the smaller of both charges counts; the ledger books the larger of the charge and what the grant holds. `python3 curve-keep.py` prints the committed megabytes of every case of `curve-keep.json` as JSON."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "curve-keep.json"), encoding="utf-8"))
MEM = FIX["memory"]


def floor_of(held, curve):
    constant = MEM["rampIdleKeepMegabytes"]
    if curve is None:
        return constant
    return min(constant, held + max(MEM["elastic"]["marginMinimumMegabytes"], math.ceil(max(0, curve - held) * MEM["elastic"]["curveKeepBasisPoints"] / 10000)))


def plateau(case):
    elastic, held, reserved = MEM["elastic"], case["observed"], case["reserved"]
    if "peak" not in case or case.get("observations", 0) < elastic["minimumObservations"] or case["ageMs"] < elastic["warmupMilliseconds"]:
        return reserved
    curve = case.get("curve")
    margin = max(elastic["marginMinimumMegabytes"], elastic["riseFactor"] * case.get("rise", 0), math.ceil(max(0, (curve or 0) - held) * elastic["curveKeepBasisPoints"] / 10000))
    target = min(reserved, held + margin)
    done = min(case["ageMs"] - elastic["warmupMilliseconds"], elastic["convergeMilliseconds"])
    return reserved - (reserved - target) * done // elastic["convergeMilliseconds"]


def committed(case):
    held, reserved, age, ramp = case["observed"], case["reserved"], case["ageMs"], case["rampMilliseconds"]
    floor = floor_of(held, case.get("curve"))
    booked = reserved
    if age < ramp:
        if age >= MEM["settledAfterMilliseconds"] and held > 0:
            booked = min(reserved, max(floor, math.ceil(held * MEM["settledKeepBasisPoints"] / 10000)))
        elif age >= MEM["rampIdleAfterMilliseconds"] and held * 10000 < reserved * MEM["rampIdleObservedBasisPoints"]:
            booked = min(reserved, max(floor, math.ceil(held * MEM["rampIdleKeepBasisPoints"] / 10000)))
        return max(min(booked, plateau(case)), held)
    return held


if __name__ == "__main__":
    print(json.dumps([committed(case) for case in FIX["cases"]]))
