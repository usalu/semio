"""🫀️ Independent model of the lease of a supervised sidecar: argv is the vectors and the sidecar protocol schema; stdout the verdict of every case."""
import json, sys


def find(node, key):
    if isinstance(node, dict):
        if key in node and isinstance(node[key], int):
            return node[key]
        node = list(node.values())
    if isinstance(node, list):
        for item in node:
            found = find(item, key)
            if found is not None:
                return found
    return None


with open(sys.argv[1], encoding="utf-8") as vectors, open(sys.argv[2], encoding="utf-8") as schema:
    cases, lease = json.load(vectors)["cases"], find(json.load(schema), "leaseMilliseconds")
print(json.dumps(["leaves" if case["renewedAgoMilliseconds"] > (case["declaredMilliseconds"] or lease) else "runs" for case in cases]))
