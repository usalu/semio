import json, sys

def full(roots, world):
    rows, edges, seen, work = {}, {}, set(), list(roots)
    while work:
        key = work.pop(0)
        if key in seen: continue
        seen.add(key)
        if key not in world: continue
        rows[key] = world[key]["fact"]; edges[key] = world[key]["children"]; work += world[key]["children"]
    return rows, edges, len(seen)

def lazy(roots, prior_rows, prior_edges, stale, world):
    rows, seen, observed = {}, set(), 0
    def visit(key):
        nonlocal observed
        if key in seen: return
        seen.add(key)
        if key in prior_rows and key not in stale:
            rows[key] = prior_rows[key]; children = prior_edges[key]
        else:
            observed += 1
            if key not in world: return
            rows[key] = world[key]["fact"]; children = world[key]["children"]
        for child in children: visit(child)
    for root in roots: visit(root)
    return rows, observed

out = []
for c in json.load(sys.stdin):
    prior_rows, prior_edges, _ = full(c.get("rootsBefore", c["roots"]), c["before"])
    for key in c.get("withoutEdges", []): prior_edges.pop(key, None)
    stale = {k for k, f in prior_rows.items() if k not in c["after"] or c["after"][k]["fact"] != f}
    want, _, reached = full(c["roots"], c["after"])
    if len(prior_edges) != len(prior_rows) or any(k not in prior_rows for k in stale):
        out.append({"name": c["name"], "kind": "full", "observed": reached, "rows": want}); continue
    rows, observed = lazy(c["roots"], prior_rows, prior_edges, stale, c["after"])
    assert rows == want, c["name"]
    out.append({"name": c["name"], "kind": "spliced", "observed": observed, "rows": want})
json.dump(out, sys.stdout, sort_keys=True)
