#!/usr/bin/env python3
"""🐍️ Independent model of the baseline rules (standard library only): reads `{"cases":[...]}` on stdin and prints, for every case, the verdict with the failing tests the stage caused and those that fail on the live tree too."""
import json
import sys


def classify(names, live):
    names = sorted(set(names))
    if live["status"] == "unknown":
        return {"verdict": "unknown", "stage": names, "preexisting": []}
    if live["status"] == "passed":
        return {"verdict": "stage-caused", "stage": names, "preexisting": []}
    known = set(live["names"])
    if not names:
        return {"verdict": "live-red" if not known else "stage-caused", "stage": [], "preexisting": []}
    stage = [n for n in names if n not in known]
    return {"verdict": "stage-caused" if stage else "live-red", "stage": stage, "preexisting": [n for n in names if n in known]}


document = json.load(sys.stdin)
print(json.dumps({
    "cases": [classify(c["names"], c["live"]) for c in document["cases"]],
}, ensure_ascii=False))
