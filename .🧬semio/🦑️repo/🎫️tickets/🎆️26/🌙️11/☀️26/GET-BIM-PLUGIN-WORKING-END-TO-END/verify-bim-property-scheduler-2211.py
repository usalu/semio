import json
from pathlib import Path

cases = json.loads(Path(__file__).with_name("bim-property-scheduler-2211.vectors.json").read_text())["cases"]
for row in cases:
    queue = [
        ("typeProbe", 32, row["typeProbe"]),
        ("previous", 16, row["previous"]),
    ]
    first = next((entry for entry in queue if entry[2]), None)
    changes = {name: remaining for name, _, remaining in queue}
    if first is not None and row["grant"] >= first[1]:
        changes[first[0]] -= 1
    assert (first[1] if first else 0) == row["expectedDemand"], row["name"]
    assert ("Pending" if first else "Published") == row["expectedStep"], row["name"]
    assert changes == {"typeProbe": row["remainingType"], "previous": row["remainingPrevious"]}, row["name"]
    print(row["name"])
