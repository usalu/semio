import json
import pathlib
import sys

cases = json.loads(pathlib.Path(sys.argv[1]).read_text())
actual = []
for case in cases:
    physical_gain = max(0, case["allocated"] - case["used"])
    target = case["hard"] + case["hysteresis"]
    next_scope = "compact" if case["host"] + physical_gain >= target else "host"
    assert next_scope == case["want"], case["name"]
    actual.append(next_scope)

print(json.dumps(actual, separators=(",", ":")))
