"""📉 Compare paired runs of the packaged Chromium model startup probe."""
import json
import statistics
import subprocess
import sys
from pathlib import Path

probe = Path(__file__).with_name("resource-timings.cjs")
reference, candidate = sys.argv[1:]
values = [[], []]
for index in range(3):
    variants = [(reference, 0), (candidate, 1)]
    if index % 2:
        variants.reverse()
    for origin, variant in variants:
        values[variant].append(json.loads(subprocess.check_output(["node", str(probe), origin], text=True)))
for origin, runs in zip((reference, candidate), values):
    print(json.dumps({
        "origin": origin,
        "readyMs": [entry["ready"] for entry in runs],
        "medianReadyMs": statistics.median(entry["ready"] for entry in runs),
        "medianSettledResourceBytes": statistics.median(entry["settledBytes"] for entry in runs),
        "completeFaceRequests": sum(
            "noto-emoji" in resource["file"] and "complete" in resource["file"]
            for entry in runs
            for resource in entry["largest"]
        ),
    }))
