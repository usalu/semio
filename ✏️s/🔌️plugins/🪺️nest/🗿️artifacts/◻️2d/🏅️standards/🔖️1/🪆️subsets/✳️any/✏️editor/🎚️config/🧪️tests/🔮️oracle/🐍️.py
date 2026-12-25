"""🔮️ Independent oracle of the facet fixtures: a mutation overwrites exactly the fields its payload names."""

import json
import pathlib
import sys

cases = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))["cases"]
failed = [case["id"] for case in cases if {**case["before"], **next(iter(case["mutation"].values()))} != case["after"]]
print(f"{len(cases) - len(failed)}/{len(cases)} cases agree")
sys.exit(1 if failed else 0)
