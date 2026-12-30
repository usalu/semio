from pathlib import Path
import json

rows = json.loads(Path(__file__).with_name("frame-drag-authority.cases.json").read_text())["cases"]
for row in rows:
    captured = frozenset(row["initial"])
    membership = set(captured)
    checked = None
    for event in row["events"]:
        if event == "check":
            checked = "frame" in membership and frozenset(membership) == captured
        elif event == "remove-node":
            membership.discard("node")
        elif event == "delete-frame":
            membership.clear()
        elif event == "commit":
            split = "commit" if checked else "refuse"
            atomic = "commit" if "frame" in membership and frozenset(membership) == captured else "refuse"
            assert (split, atomic) == (row["expected"]["split"], row["expected"]["atomic"]), row["id"]
print(f"Independent set reference passed: {len(rows)} cases")
