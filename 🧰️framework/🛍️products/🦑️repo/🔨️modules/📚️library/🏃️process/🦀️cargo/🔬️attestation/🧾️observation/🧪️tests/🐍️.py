import json
import sys
with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
result = {}
for item in fixture["cases"]:
    units = sum(line.get("reason") == "compiler-artifact" for line in item["lines"])
    builds = sum(line.get("reason") == "build-script-executed" for line in item["lines"])
    finish = [line.get("success") for line in item["lines"] if line.get("reason") == "build-finished"]
    boundary = next((index for index, line in enumerate(item["lines"]) if line.get("reason") == "build-finished"), len(item["lines"]))
    late = any(line.get("reason") in ("compiler-artifact", "build-script-executed") for line in item["lines"][boundary + 1:])
    valid = item["status"] == 0 and units > 0 and finish == [True] and not late
    result[item["id"]] = {"valid": valid, "units": units, "buildScripts": builds}
print(json.dumps(result, separators=(",", ":")))
