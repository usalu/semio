"""📌️ Independent model of a reclaim beside pins that change while it runs: the objects are offered in order, one pinned when its turn comes stays, and the pins are read again only after they changed. Reads the vectors from stdin and writes {"results": [...]}.
Der unabhängige Rechner einer Rückgewinnung neben Pins, die sich währenddessen ändern."""
import json
import sys


def run(objects, case):
    removed = pinned = 0
    reads = 0
    held = set()
    changed = True
    for index in range(objects):
        if changed:
            reads += 1
            changed = False
        if index in held:
            pinned += 1
            continue
        removed += 1
        if removed == case.get("pinAfterRemovals"):
            held = set(case["pin"])
            changed = True
    return {"removed": removed, "pinned": pinned, "reads": reads}


given = json.load(sys.stdin)
json.dump({"results": [run(given["objects"], case) for case in given["cases"]]}, sys.stdout)
