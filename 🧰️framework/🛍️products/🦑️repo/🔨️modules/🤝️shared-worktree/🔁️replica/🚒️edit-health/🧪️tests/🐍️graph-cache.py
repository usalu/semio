import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("🔣️graph-cache.json").read_text())
root, value, expires, loads, errors = None, None, 0, 0, 0
for row in fixture["steps"]:
    if row["at"] >= expires or row["root"] != root or row["refresh"]:
        loads += 1
        root, value, expires = row["root"], loads, row["at"] + 30000
    errors += value != row["expected"]
errors += fixture["expiredAt"] < expires
print(f"{errors} mismatches")
raise SystemExit(bool(errors))
