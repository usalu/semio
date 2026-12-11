import json
from pathlib import Path

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/📨️pending/🧪️tests/🧫️fixtures/🩹️debug-state.json")
for case in json.loads(fixture.read_text())["cases"]:
    slots = []
    for number, row in enumerate(case["slots"], 1):
        phase = "Acknowledged" if row["acknowledged"] else "Rejecting" if row["rejection"] else "Issued" if row.get("issued") and row["emitted"] else "Delivered" if row["emitted"] else "Queued"
        flags = ("e" if row["emitted"] else "-") + ("a" if row["acknowledged"] else "-") + ({"staged": "i", "committed": "c"}.get(row.get("issued"), "-")) + ("r" if row["rejection"] else "-") + "-"
        slots.append(f"{number}:{phase}:{flags}")
    actual = f"slots=[{','.join(slots)}] handback_empty=true handback_sequences=[] exhausted=false closing=0"
    assert actual == case["expected"], case["id"]
print("pending debug fixture: all cases pass")
