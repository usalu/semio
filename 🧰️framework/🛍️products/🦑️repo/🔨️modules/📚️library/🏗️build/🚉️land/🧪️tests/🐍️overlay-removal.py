import json
import sys


def run(case):
    calls = 0
    sleeps = 0
    script = case["script"]
    for attempt in range(1, case["attempts"] + 1):
        calls += 1
        outcome = script[min(attempt - 1, len(script) - 1)]
        if outcome == "ok":
            return {"result": None, "calls": calls, "sleeps": sleeps}
        if outcome not in case["codes"] or attempt == case["attempts"]:
            return {"result": outcome, "calls": calls, "sleeps": sleeps}
        sleeps += 1


print(json.dumps([run(case) for case in json.load(sys.stdin)["cases"]]))
