"""📊 Summarize alternating public Graph samples from one physical generation."""

import json
from pathlib import Path
from statistics import median
import sys


PHASES = {
    "elapsed": None,
    "aggregate": "graph.custody.aggregate-capture",
    "implementation": "graph.custody.implementation-capture",
    "generation": "graph.custody.generation-read",
    "implementationRecheck": "graph.custody.implementation-recheck",
}


def describe(values):
    return {"samples": [round(n, 2) for n in values], "median": round(median(values), 2),
            "range": [round(min(values), 2), round(max(values), 2)]}


pairs = {f"{mode}/{subject}": {} for mode in ("stdout", "file") for subject in ("prior", "candidate")}
for line in Path(sys.argv[1]).read_text().splitlines():
    if not line.startswith('{"version":1,"args":'):
        continue
    row = json.loads(line)
    if "pair" not in row:
        continue
    assert row["exit"] == 0
    assert all(not phase.startswith(("door.", "source.")) for phase in row["phases"])
    assert "graph.native-current.ingress-served" in row["phases"]
    mode = "file" if any(arg.startswith("--file=") for arg in row["args"]) else "stdout"
    samples = pairs[f"{mode}/{row['pair']}"]
    assert row["turn"] not in samples
    samples[row["turn"]] = row
summary = {}
for key, rows in pairs.items():
    assert sorted(rows) == list(range(5)), key
    summary[key] = {
        name: describe([row["elapsedMs"] if phase is None else row["phases"][phase]["elapsedMs"]
                        for _, row in sorted(rows.items())]) for name, phase in PHASES.items()
    }
print(json.dumps(summary, indent=2))
