"""🔮️ Independent oracle of the facet fixtures: a mutation overwrites exactly the fields its payload names."""

import json
import pathlib
import sys

cases = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))["cases"]
FIELDS = {"setSelection": {"keys": "selection"}, "setHeld": {"keys": "held"}, "setPointer": {"hovered": "hovered", "cursor": "cursor"}}
failed = []
for case in cases:
    ((name, payload),) = case["mutation"].items()
    if {**case["before"], **{FIELDS[name][key]: value for key, value in payload.items()}} != case["after"]:
        failed.append(case["id"])
print(f"{len(cases) - len(failed)}/{len(cases)} cases agree")
sys.exit(1 if failed else 0)
