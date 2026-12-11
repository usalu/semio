"""🪨️ Independent Python oracle (standard library only) of what a grant that carries a measured `unitPeakMegabytes` is charged. Contract modelled, not the implementation: the charge of a ramping grant that is settled (`settledAfterMilliseconds`, the larger of 1024 MB (`memory.rampIdleKeepMegabytes`) and 150 percent of what it holds), of a retained grant that is settled (the larger of 125 percent of what it holds and what it holds plus 256 MB), and of a grant past its ramp (what it holds) is raised to the unit peak times (10000 + margin) / 10000, never above its reservation (a quiet grant is never raised); the ledger books the larger of the charge and what the grant holds. `python3 🐍️.py` prints the committed megabytes of every charge case of `🧫️fixtures.json` as JSON."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures.json"), encoding="utf-8"))
SETTLED_AFTER, KEEP, KEEP_BASIS, RETAINED_MARGIN, RETAINED_BASIS = 900000, 1024, 15000, 256, 12500


def committed(case):
    grant, age = case["grant"], case["ageMs"]
    reserved, held, quiet, retained = grant["reservedMegabytes"], grant["observedMegabytes"], grant.get("quiet", False), grant.get("retainReservation", False)
    ramping = not quiet and age < grant.get("rampMilliseconds", 60000)
    floor = 0 if quiet or "unitPeakMegabytes" not in grant else min(reserved, math.ceil(grant["unitPeakMegabytes"] * (10000 + FIX["unitPeakMarginBasisPoints"]) / 10000))
    if retained:
        base = min(reserved, max(math.ceil(held * RETAINED_BASIS / 10000), held + RETAINED_MARGIN)) if age >= SETTLED_AFTER and held > 0 else reserved
        return max(max(base, floor), held)
    if ramping:
        base = min(reserved, max(KEEP, math.ceil(held * KEEP_BASIS / 10000))) if age >= SETTLED_AFTER and held > 0 else reserved
        return max(max(base, floor), held)
    return max(held, floor)


if __name__ == "__main__":
    print(json.dumps([committed(case) for case in FIX["charges"]]))
