"""🔮️ Independent oracle of the use of sealed code (standard library): a note holds unless its process is gone or started after the note was written."""
import json
import pathlib
import sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🪧️code-use.json").read_text(encoding="utf-8"))


def holds(marked, seen):
    if seen == "gone":
        return False
    if seen == "unknown" or marked is None:
        return True
    return not seen - marked > fixture["toleranceMs"]


failures = [case["name"] for case in fixture["cases"] if holds(case["markedMs"], case["seen"]) != case["holds"]]
print(f"{len(fixture['cases'])} cases, {len(failures)} failed")
for failure in failures:
    print(failure)
sys.exit(1 if failures else 0)
