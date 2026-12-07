"""🐍 Independent oracle of the component source list: reads the vectors on stdin, prints the source tree digest and every case's verdict as JSON."""
import hashlib, json, re, sys

def sha(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()

def digest(rows):
    ordered = sorted(rows, key=lambda row: "\0".join(row).encode("utf-8"))
    return hashlib.sha256(json.dumps(ordered, ensure_ascii=False, separators=(",", ":")).encode("utf-8")).hexdigest()

def verdict(case, rows, tree):
    if case["receipt"] == "missing":
        return {"kind": "unattested", "reason": "receipt-missing"}
    if case["sources"] == "missing":
        return {"kind": "unattested", "reason": "sources-missing"}
    if case["sources"] == "corrupt":
        return {"kind": "unattested", "reason": "sources-unreadable"}
    if case["receipt"] == "other":
        return {"kind": "unattested", "reason": "sources-unbound"}
    live = dict(tree)
    for path, text in case["edits"].items():
        if text is None:
            live.pop(path, None)
        else:
            live[path] = sha(text)
    changed = [path for path, recorded in sorted(rows, key=lambda row: "\0".join(row).encode("utf-8")) if live.get(path) != recorded]
    contract = [path for path in sorted(changed) if any(path.startswith(root) for root in CONTRACT["contractRoots"]) and re.search(CONTRACT["contractPathPattern"], path)]
    return {"kind": "current"} if not changed else {"kind": "stale", "changedCount": len(changed), "paths": changed[:8], "contractPaths": contract[:CONTRACT["maximumSubjects"]]}

data = json.load(sys.stdin)
vectors = data["vectors"]
CONTRACT = data["contract"]
tree = {path: sha(text) for path, text in vectors["files"].items()}
rows = [[path, value] for path, value in tree.items()]
print(json.dumps({"sourceTreeDigest": digest(rows), "verdicts": [verdict(case, rows, tree) for case in vectors["cases"]]}, ensure_ascii=False))
