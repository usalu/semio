import json
import sys

data = json.load(sys.stdin)
out = {}
for case in data["cases"]:
    if case.get("mountIno") or case.get("liveIno"):
        out[case["id"]] = {"outcome": "foreign"}
        continue
    fields = [key for key in ("dev", "ino", "size", "filesystemBytes", "maximumPhysicalBytes") if key in case.get("receipt", {})]
    out[case["id"]] = {"outcome": "reconciled", "fields": fields} if fields else {"outcome": "current", "fields": []}
print(json.dumps(out))
