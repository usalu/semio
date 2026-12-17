"""🧱️ Independent Python oracle of the grant-timeout law (standard library only): holdable = floor(max(0, total - floor - interactive) * budget / 10000); a unit that needs more than the host's physical memory beside its floor is refused (`no-host-fits`, no machine holds it); a unit within the holdable memory whose growth timed out is never refused: it is `held` while the free memory minus the margin (total * margin / 10000) is short of its estimate and `serial` once it covers it (an unknown free memory counts as covering); only the measured peak of a finished unit is a hint. usage: 🐍️.py <vectors.json> prints a JSON list of {first, final, reason, hintBeforeDone, hintAfterDone}, one per case."""
import json, sys

def decide(host, row):
    need = row["needMegabytes"]
    holdable = max(0, host["totalMegabytes"] - host["floorMegabytes"] - host["interactiveReserveMegabytes"]) * host["budgetBasisPoints"] // 10000
    if need > host["totalMegabytes"] - host["floorMegabytes"]:
        return {"first": "refused", "final": "refused", "reason": "no-host-fits", "hintBeforeDone": None, "hintAfterDone": None}
    margin = host["totalMegabytes"] * host["marginBasisPoints"] // 10000
    def state(available):
        return "serial" if available is None or available - margin >= need else "held"
    first = state(row["availableMegabytes"])
    after = row["availableAfterMegabytes"]
    final = state(after if after is not None else row["availableMegabytes"])
    return {"first": first, "final": final, "reason": None, "hintBeforeDone": None, "hintAfterDone": row["doneMegabytes"]}

vectors = json.load(open(sys.argv[1]))
print(json.dumps([decide(vectors["host"], row) for row in vectors["cases"]]))
