import json
import sys

cases = json.load(open(sys.argv[1], encoding="utf-8"))
results = {}
for case in cases:
    blocker = None
    if not (case["mode"] == "shared" and case["held"]):
        for index, (mode, cohort, yielding, age) in enumerate(case["ahead"]):
            if mode == "exclusive" and (yielding or case["mode"] == "shared" and age >= case["preference"]):
                continue
            if case["cohort"] and mode == "shared" and cohort:
                continue
            blocker = index
            break
    results[case["id"]] = blocker
print(json.dumps(results))
