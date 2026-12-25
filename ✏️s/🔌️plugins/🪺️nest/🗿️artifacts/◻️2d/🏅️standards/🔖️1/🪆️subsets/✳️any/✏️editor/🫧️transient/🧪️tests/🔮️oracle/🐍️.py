"""🔮️ Independent oracle of the facet fixtures: a mutation overwrites exactly the fields its payload names."""

import cmath
import json
import math
import pathlib
import sys

cases = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))["cases"]

def turned(state):
    """🔄️ The signed angle of a rotation gesture, from complex division instead of the editor's two arctangents."""
    if not state["turn"]:
        return None
    pivot = complex(*state["turn"])
    return round(math.degrees(cmath.phase((complex(*state["dragTo"]) - pivot) / (complex(*state["dragFrom"]) - pivot))), 9)


failed = [case["id"] for case in cases if {**case["before"], **next(iter(case["mutation"].values()))} != case["after"] or turned(case["after"]) != case.get("degrees")]
print(f"{len(cases) - len(failed)}/{len(cases)} cases agree")
sys.exit(1 if failed else 0)
