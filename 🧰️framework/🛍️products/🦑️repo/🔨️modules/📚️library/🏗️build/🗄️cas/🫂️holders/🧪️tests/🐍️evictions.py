import json
import re
import sys

corpus = json.load(sys.stdin)
result = []
for case in corpus["cases"]:
    attempts = [] if case["dryRun"] else [row["key"] for row in case["attempts"] if row["result"] == "removed" and re.fullmatch(r"[0-9a-f]{64}", row["key"])]
    keys = sorted(set(attempts))[:corpus["maximumKeys"]]
    result.append({"unitKeys": keys, "omittedUnitKeys": sum(key not in keys for key in attempts)})
json.dump(result, sys.stdout)
