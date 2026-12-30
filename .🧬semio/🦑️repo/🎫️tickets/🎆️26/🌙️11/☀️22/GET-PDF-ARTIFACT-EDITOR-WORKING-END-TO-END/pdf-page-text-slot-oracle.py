"""🧪 Materialize a reference text projection and compare operand boundaries."""
from pathlib import Path
import json

fixture = json.loads(Path(__file__).with_name("pdf-page-text-slot-cursor.json").read_text())
for case in fixture:
    text = ""
    slots = []
    for operation, (kind, *values) in enumerate(case["ops"]):
        if kind in {"line", "next", "unreadable-next", "matrix", "move"} and text and not text.endswith("\n"):
            text += "\n"
        if kind == "array":
            for item, value in enumerate(values):
                if value is not None:
                    slots.append([operation, item, len(text), len(value)])
                    text += value
        elif kind in {"show", "next"}:
            value = values[0]
            slots.append([operation, None, len(text), len(value)])
            text += value
    assert slots == case["slots"], (case, slots)
print(f"{len(fixture)} independent page text slot projections")
