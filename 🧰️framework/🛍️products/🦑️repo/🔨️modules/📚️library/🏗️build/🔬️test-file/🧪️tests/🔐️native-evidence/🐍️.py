import json
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    fixture = json.load(source)
result = {}
for item in fixture["cases"]:
    row = {"mode": "cargo", "status": "passed", "pass": 2, "fail": 0}
    row.update(item["patch"])
    result[item["id"]] = row["mode"] == "cargo" and row["status"] == "passed" and type(row["pass"]) is int and row["pass"] > 0 and row["fail"] == 0 and not row.get("shared", False) and "ranOn" not in row
print(json.dumps(result, separators=(",", ":")))
