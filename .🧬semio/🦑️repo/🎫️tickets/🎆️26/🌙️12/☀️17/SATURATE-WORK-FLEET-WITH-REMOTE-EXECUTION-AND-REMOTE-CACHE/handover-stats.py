"""Counts the offload receipts of the unit-cache wrapper in a time window: python3 handover-stats.py FROM_EPOCH_S TO_EPOCH_S [LANE]."""
import collections
import json
import sys

root = "/Users/ueli/Documents/semio/.cache/b/r/m/u/x/"
start, end = float(sys.argv[1]) * 1000, float(sys.argv[2]) * 1000
lane = sys.argv[3] if len(sys.argv) > 3 else None
kinds = collections.Counter()
for line in open(root + "offload.jsonl"):
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if not start <= row["atMs"] <= end or (lane and row.get("lane") != lane):
        continue
    key = row["kind"] if row["kind"] == "offload-run" else "%s %s: %s" % (row["kind"], row.get("reason"), (row.get("detail") or "")[:50])
    kinds[key] += 1
for key, count in kinds.most_common():
    print(count, key)
print("total", sum(kinds.values()))
