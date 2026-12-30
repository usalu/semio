"""🔮️ Age, then budget, never inside the quiet time: an independent answer for the cases of the closure content area."""
import json
import sys

request = json.load(sys.stdin)
area = request["area"]
answers = []
for case in request["cases"]:
    quiet = [unit for unit in case["units"] if unit["ageMs"] < area["quietMs"]]
    removed = [unit for unit in case["units"] if unit not in quiet and unit["ageMs"] >= area["unusedAgeMs"]]
    remaining = sum(unit["bytes"] for unit in case["units"] if unit not in removed)
    for unit in sorted(case["units"], key=lambda unit: (-unit["ageMs"], unit["name"])):
        if remaining <= area["budgetBytes"]:
            break
        if unit not in removed and unit not in quiet:
            removed.append(unit)
            remaining -= unit["bytes"]
    answers.append(sorted(unit["name"] for unit in removed))
print(json.dumps(answers))
