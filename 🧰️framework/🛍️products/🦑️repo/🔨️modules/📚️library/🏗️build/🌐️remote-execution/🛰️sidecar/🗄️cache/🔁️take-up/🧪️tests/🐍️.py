"""🔁️ Independent model of what the successor of a hand-over takes up: a collection that was cut short or a mark that is passed, once, unless the normal guard already started one. Reads the fixture on stdin and writes the decisions as JSON.
Das unabhängige Modell dessen, was der Nachfolger wieder aufnimmt."""
import json
import sys
from fractions import Fraction


def decide(case, high):
    if case["started"]:
        return {"reason": None, "arrivingBytes": 0}
    last = case["last"]
    if last is not None and last["status"] == "failed":
        return {"reason": "cut-short", "arrivingBytes": last["arrivingBytes"]}
    passed = case["heldBytes"] > case["capBytes"] * Fraction(str(high))
    return {"reason": "mark" if passed else None, "arrivingBytes": 0}


data = json.load(sys.stdin)
json.dump([decide(case, data["highWatermark"]) for case in data["cases"]], sys.stdout)
