import hashlib
import json
import os
import sys

data = json.load(sys.stdin)
out = []
for case in data["cases"]:
    head = [data["recipe"], case["scope"], data["runtime"], data["platform"], data["arch"], data["modeIdentity"][case["mode"]], case["members"], case["linkRoot"]]
    digest = hashlib.sha256(json.dumps(head, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))
    for row in case["material"]:
        raw = row["text"].encode("utf-8")
        digest.update(json.dumps([row["path"], len(raw)], separators=(",", ":"), ensure_ascii=False).encode("utf-8"))
        digest.update(raw)
    out.append(digest.hexdigest())


def confined(root, row):
    target = os.path.normpath(os.path.join(os.path.dirname(row["link"]), row["target"]))
    return os.path.commonpath([root, target]) == root


print(json.dumps({"keys": out, "confined": [all(confined(case["linkRoot"], row) for row in case["links"]) for case in data["links"]]}))
