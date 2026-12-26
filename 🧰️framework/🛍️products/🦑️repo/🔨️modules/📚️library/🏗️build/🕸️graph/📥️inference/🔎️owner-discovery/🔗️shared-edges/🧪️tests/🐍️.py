"""🧪️ Independent model of ./🔣️.json: what each target reaches by its own walk over the module graph, and how many module reads a walk per target costs against one read per module. Reads the fixture on stdin. Standard library only."""
import json
import sys

d = json.load(sys.stdin)
reached, generated, walked = {}, {}, 0
for target, entries in d["targets"].items():
    seen, made, pending = set(), set(), list(entries)
    while pending:
        module = pending.pop()
        if module in seen:
            continue
        seen.add(module)
        for edge in d["modules"][module]:
            (made.add if edge.startswith("@generated/") else pending.append)(edge)
    reached[target], generated[target] = sorted(seen), sorted(made)
    walked += len(seen)
print(json.dumps({"reads": len(set().union(*reached.values())), "readsPerTargetWalk": walked, "reached": reached, "generated": generated}))
