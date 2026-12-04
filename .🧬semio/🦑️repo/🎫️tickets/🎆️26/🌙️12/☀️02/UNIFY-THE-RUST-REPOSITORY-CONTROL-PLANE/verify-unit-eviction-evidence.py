import argparse
import json
from pathlib import Path
import re

root = Path(__file__).parent
corpus = json.loads((root / "unit-eviction-evidence-cases.json").read_text())

def oracle(case):
    attempts = [] if case["dryRun"] else [row["key"] for row in case["attempts"] if row["result"] == "removed" and re.fullmatch(r"[0-9a-f]{64}", row["key"])]
    keys = sorted(set(attempts))[:corpus["maximumKeys"]]
    return {"unitKeys": keys, "omittedUnitKeys": sum(key not in keys for key in attempts)}

def check(event):
    assert event["version"] == 1 and event["reason"] == "capacity"
    assert isinstance(event["atMs"], int) and event["atMs"] >= 0
    assert isinstance(event["pid"], int) and event["pid"] > 0
    assert isinstance(event["role"], str) and 0 < len(event["role"]) <= 64
    for name in ("capacity", "capacityBytes", "omittedUnitKeys"):
        assert isinstance(event[name], int) and event[name] >= 0
    keys = event["unitKeys"]
    assert keys == sorted(set(keys)) and len(keys) <= corpus["maximumKeys"]
    assert all(re.fullmatch(r"[0-9a-f]{64}", key) for key in keys)

parser = argparse.ArgumentParser()
parser.add_argument("--event-log", type=Path)
args = parser.parse_args()
for case in corpus["cases"]:
    assert oracle(case) == {"unitKeys": case["keys"], "omittedUnitKeys": case["omitted"]}, case["name"]
print("independent oracle: 5 neutral cases passed")
if args.event_log:
    events = [json.loads(line) for line in args.event_log.read_text().splitlines() if line.strip()]
    event = next(row for row in reversed(events) if row.get("reason") == "capacity")
    try:
        check(event)
    except (AssertionError, KeyError) as error:
        raise SystemExit("RED: current capacity event lacks valid bounded per-key evidence: " + str(error))
    print("capacity event satisfies evidence contract")
