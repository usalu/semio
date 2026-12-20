import hashlib
import json
import posixpath
import sys

data = json.load(sys.stdin)
cases = data["cases"]
pins = []
for case in cases["pins"]:
    bound = set()
    dead = []
    consumers = []
    for row in case["observations"]:
        if row["root"] == "absent":
            dead.append(row["id"])
            continue
        keys = set()
        unbound = row["root"] == "present" and len(row["rows"]) > 0 and all(len(item["targets"]) > 0 and all(target is None for target in item["targets"]) for item in row["rows"])
        for item in ([] if unbound else row["rows"]):
            keys.add(item["generation"][:20])
            keys.update(target for target in item["targets"] if target is not None)
        bound |= keys
        consumers.append({"id": row["id"], "keys": sorted(keys)})
    pins.append({"bound": sorted(bound), "dead": sorted(dead), "consumers": sorted(consumers, key=lambda row: row["id"])})
ids = [hashlib.sha256(root.encode("utf-8")).hexdigest()[:20] for root in cases["ids"]]
rebase = []
for case in cases["rebase"]:
    neutral = posixpath.join(case["storeRoot"], data["directory"], data["neutralRoot"])
    rebase.append([
        {"sourceDirectory": posixpath.join(neutral, posixpath.relpath(row["sourceDirectory"], case["workspace"])), "targetDirectory": row["targetDirectory"]}
        for row in case["bindings"]
    ])
print(json.dumps({"pins": pins, "ids": ids, "rebase": rebase}))
