"""🪨️ Independent model of what a collection removes: everything old enough that the ledger names (an area's unit, a retired root), and an unknown entry only outside the checkout cache root. Reads 🔣️.json and prints per mode the removed and the named paths."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))


def outcome(mode):
    only = mode["request"].get("only")
    removed, named = [], []
    for row in fixture["entries"]:
        kind, path = row["class"], f'{row["root"]}:{row["path"]}'
        if kind == "unknown" and row["root"] == "native":
            named.append(path)
        elif only is not None and ("undeclared" if kind == "unknown" else kind) not in only:
            continue
        elif not mode["request"].get("dryRun"):
            removed.append(path)
    return {"removed": sorted(removed), "named": sorted(named)}


print(json.dumps([outcome(mode) for mode in fixture["modes"]]))
