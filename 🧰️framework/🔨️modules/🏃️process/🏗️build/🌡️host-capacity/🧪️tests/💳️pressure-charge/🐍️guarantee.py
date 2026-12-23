"""💳️ Independent Python model (standard library only) of the progress guarantee of the admission decision: with nothing of ours running (a warden hold waits with `warden-held` before any memory rule), the oldest request that waits on memory only because the pressure charge lowered the available memory is admitted when it fits the raw sampled available memory above the floor. Modelled from the contract, not the implementation: argv[1] is the policy file, argv[2] the case list; prints one `[verdict, reason, reservedMegabytes]` per case."""
import json
import sys

policy = json.load(open(sys.argv[1], encoding="utf8"))["hostCapacity"]
memory, rules = policy["memory"], policy["memory"].get("pressureCharge")


def decide(case):
    host, need, grants = case["host"], case["needMegabytes"], case.get("grants", [])
    total, raw = host["totalMegabytes"], host["availableMegabytes"]
    floor = min(total, max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], total * memory["floorBasisPoints"] // 10000)))
    reserve = min(total, max(memory["interactiveReserveMinimumMegabytes"], min(memory["interactiveReserveMaximumMegabytes"], total * memory["interactiveReserveBasisPoints"] // 10000)))
    taken = 0
    if rules is not None:
        compressed = host["compressedMegabytes"]
        credited = compressed * memory["compressedReclaimBasisPoints"] // 10000 if host["pressure"] == "normal" and host.get("platform") != "darwin" else 0
        allowed = compressed * (10000 - rules["compressedBasisPoints"]) // 10000
        swapped = int(max(0, host["swapUsedMegabytes"] - total * rules["swapToleratedBasisPoints"] // 10000) * rules["swapBasisPoints"] / 10000)
        ceiling = total * rules["maximumBasisPoints"] // 10000 if "maximumBasisPoints" in rules else float("inf")
        taken = min(raw, max(0, credited - allowed) + swapped, ceiling)
    if host.get("wardenHeldSubjects", 0) > 0:
        return ["wait", "warden-held", 0]
    held = sum(grant["observedMegabytes"] for grant in grants)
    unmanaged = max(0, total - raw - held) + taken
    available = raw - taken
    budget = max(0, total - floor - max(unmanaged, reserve)) * memory["budgetBasisPoints"] // 10000 - held
    if need <= available - floor and need <= budget:
        return ["admit", "fits", need]
    if not grants and taken > 0 and need <= raw - floor:
        return ["admit", "fits", need]
    return ["wait", "memory", 0]


print(json.dumps([decide(case) for case in json.load(open(sys.argv[2], encoding="utf8"))]))
