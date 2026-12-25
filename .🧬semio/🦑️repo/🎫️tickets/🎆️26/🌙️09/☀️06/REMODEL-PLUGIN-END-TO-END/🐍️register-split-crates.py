"""📇️ Registers the remodel crates cmd-view, mesh-edit, mesh-export and capture in the build owners of a build copy, after the entry that precedes them in live. Usage (repo root): register-split-crates.py <tree>; idempotent."""
import json, sys

NAMES = ["semio-s-artifact-remodel-remodeling-" + part for part in ("cmd-view", "mesh-edit", "mesh-export", "capture")]

def owners(document):
    if isinstance(document, list) and document and isinstance(document[0], dict) and "manifest" in document[0] and "root" in document[0]:
        return document
    for value in document.values() if isinstance(document, dict) else document if isinstance(document, list) else ():
        found = owners(value)
        if found is not None and any(row.get("name") == "semio-s-artifact-remodel-remodeling-cmd-workflow" for row in found):
            return found
    return None

path = sys.argv[1] + "/📋️build-owners.json"
text = open(path, encoding="utf8").read()
live, tree = json.load(open("📋️build-owners.json", encoding="utf8")), json.loads(text)
source, target = owners(live), owners(tree)
if source is None or target is None:
    sys.exit("owner list not found")
known = {row["name"] for row in target}
added = 0
for index, row in enumerate(source):
    if row["name"] in NAMES and row["name"] not in known:
        before = {item["name"] for item in source[:index]}
        position = max((at for at, item in enumerate(target) if item["name"] in before), default=-1)
        target.insert(position + 1, row)
        known.add(row["name"])
        added += 1
if added:
    open(path, "w", encoding="utf8").write(json.dumps(tree, ensure_ascii=False, indent=2) + ("\n" if text.endswith("\n") else ""))
missing = [name for name in NAMES if name not in known]
print(f"{path}: added {added}, missing {missing}")
sys.exit(bool(missing))
