import json
import sys

out = []
for case in json.load(sys.stdin)["cases"]:
    rows = case["generations"]
    live = {row["scope"] for row in rows if row["shape"] == "neutral" and row["pinned"]}
    dead = sorted(row["key"] for row in rows if row["shape"] == "neutral" and not row["pinned"] and row["scope"] in live)
    bound = sorted(row["key"] for row in rows if row["pinned"] or row["shape"] == "legacy")
    out.append({"dead": dead, "bound": bound})
print(json.dumps(out))
