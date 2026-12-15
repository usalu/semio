import json, re, sys

def line(row):
    if row["mode"] == "never": return None
    b = lambda t: re.sub(r"[^a-zA-Z0-9._:+-]", "_", t)[:80]
    body = {"crate": b(row["crate"]), "target": b(row["target"]), "mode": b(row["mode"]), "offload": row["offload"], "queue": row["queue"], "reason": b(row["reason"])}
    if row.get("detail"): body["detail"] = b(row["detail"])
    return "[unit-cache] offload-decision " + json.dumps(body, separators=(",", ":"))

print(json.dumps([line(r) for r in json.load(sys.stdin)["cases"]]))
