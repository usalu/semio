"""🐍️ Independent oracle of the closure content record bounds: which records one prune removes, oldest first."""
import json, sys

def prune(case):
    limits, kept, total, gone = case["limits"], 0, 0, []
    full = False
    for row in sorted(case["rows"], key=lambda row: (row["mtimeMs"], row["name"]), reverse=True):
        full = full or case["now"] - row["mtimeMs"] > limits["maximumAgeMilliseconds"] or kept >= limits["maximumRecords"] or total + row["bytes"] > limits["maximumBytes"]
        if full:
            gone.append(row["name"])
        else:
            kept, total = kept + 1, total + row["bytes"]
    return gone[::-1][: limits["batch"]]

with open(sys.argv[1], encoding="utf-8") as source:
    print(json.dumps([prune(case) for case in json.load(source)]))
