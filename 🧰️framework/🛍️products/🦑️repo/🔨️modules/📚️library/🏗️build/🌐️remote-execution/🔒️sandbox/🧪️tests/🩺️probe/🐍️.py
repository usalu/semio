"""🩺️ Independent model of a worker waiting for its own sandbox: reads the cases and states what it may run with, how long it pauses and what it says, without any of the worker's code."""
import json, sys

OWN = {"darwin": "darwin-sandbox", "linux": "linux-sandbox"}
FIRST, FACTOR, MAXIMUM = 2000, 2, 180000


def outcome(case):
    own = OWN.get(case["platform"])
    if case["requested"] != "auto" or own is None:
        return {"sandbox": case["requested"] if case["requested"] != "auto" else "isolated-root", "pauses": [], "reasons": []}
    reasons = []
    for answer in case["answers"]:
        if answer == "confines":
            break
        reasons.append(answer)
    pauses = [min(FIRST * FACTOR ** at, MAXIMUM) for at in range(len(reasons))]
    return {"sandbox": own if "confines" in case["answers"] else None, "pauses": pauses, "reasons": reasons}


table = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps({case["id"]: outcome(case) for case in table["cases"]}))
