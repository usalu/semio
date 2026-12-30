"""🐍️ Second implementation: which stage overlays of one base the class `overlays` removes."""
import json, sys

case = json.load(sys.stdin)
ordered = sorted(case["overlays"], key=lambda row: row["ageHours"])
print(json.dumps([] if case.get("locked") else sorted(row["name"] for index, row in enumerate(ordered) if index >= case["newest"] and row["ageHours"] > case["maximumAgeHours"])))
