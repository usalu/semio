import json, os, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
out = {"workers": {}, "keys": {}, "bindings": {}}
for row in fixture["bindings"]:
    base, receipt = row.get("candidate", "live"), row["receipt"]
    frozen = receipt and receipt["mode"] == "root"
    matched = receipt and (base == "lane" or not frozen and base == receipt["live"])
    bind = bool(matched and (receipt["consistent"] or frozen) and receipt["marker"] == fixture["digest"])
    out["bindings"][row["id"]] = {"root": receipt["live"] if bind else base, "snapshot": bind}
for row in fixture["workers"]:
    out["workers"][row["id"]] = {"root": "live", "sourceRoot": "lane" if row["snapshot"] else None}
for row in fixture["keys"]:
    fields = [row["root"], row["arguments"], row["tool"], row["graphPolicy"], row["grant"], row["owner"], row["digest"]]
    out["keys"][row["id"]] = json.dumps(fields, separators=(",", ":"), ensure_ascii=False)
print(json.dumps(out))
