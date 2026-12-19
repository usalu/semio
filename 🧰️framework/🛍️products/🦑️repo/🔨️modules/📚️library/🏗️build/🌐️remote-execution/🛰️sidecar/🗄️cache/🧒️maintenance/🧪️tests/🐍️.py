"""🧒️ Independent model of the cache maintenance child: the verdict of a run from its facts and whether the silence of the child reached the bound. Reads the cases file named by argv[1] and writes {"verdicts": [...], "stalls": [...]} as JSON.
Das unabhängige Modell des Cache-Wartungs-Kindes."""
import json
import sys


def verdict(case):
    if case["stalled"]:
        return "stalled"
    if case["aborted"]:
        return "cancelled"
    return "success" if case["exit"] == 0 and case["answered"] else "failure"


def stalled(case):
    return case["nowMs"] - case["lastBeatMs"] >= case["stallMilliseconds"]


cases = json.load(open(sys.argv[1]))
json.dump({"verdicts": [verdict(c) for c in cases["verdicts"]], "stalls": [stalled(c) for c in cases["stalls"]]}, sys.stdout)
