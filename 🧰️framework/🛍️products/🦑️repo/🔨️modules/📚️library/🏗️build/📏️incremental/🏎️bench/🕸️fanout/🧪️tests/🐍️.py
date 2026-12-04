#!/usr/bin/env python3
"""🐍️ Independent model of the rebuild fan-out (standard library only): `<schema> <corpus>` computes, by repeated expansion to a fixed point instead of a graph walk, the crates that rebuild when each queried crate changes, their distance, their own fan-in, the shared hubs and the relinked binaries, printed as JSON."""
import json, sys

policy = json.load(open(sys.argv[1], encoding="utf-8"))["definitions"]["Policy"]["const"]
corpus = json.load(open(sys.argv[2], encoding="utf-8"))
meta = corpus["metadata"]
members = set(meta["workspace_members"])
name = {p["id"]: p["name"] for p in meta["packages"]}
targets = {p["id"]: p["targets"] for p in meta["packages"]}
edges = set()
for node in meta["resolve"]["nodes"]:
    if node["id"] not in members:
        continue
    for dep in node["deps"]:
        kinds = [k["kind"] or "normal" for k in dep.get("dep_kinds", [])] or ["normal"]
        if dep["pkg"] in members and any(k in policy["edgeKinds"] for k in kinds):
            edges.add((node["id"], dep["pkg"]))


def reach(start):
    found = {start: 0}
    depth = 0
    while True:
        depth += 1
        new = {a for (a, b) in edges if b in found and a not in found}
        if not new:
            break
        for a in new:
            found[a] = depth
    del found[start]
    return found


def shared(n, fan_in):
    return fan_in >= policy["sharedMinimumDependents"] or any(t in policy["sharedNameTokens"] for t in n.lower().replace("_", "-").split("-"))


def binaries(i):
    return sorted(t["name"] for t in targets[i] if any(k in policy["binaryKinds"] for k in t["kind"]))


def report(crate):
    start = next((i for i in members if name[i] == crate), None)
    if start is None:
        return {"found": False, "dependents": [], "binaries": [], "counts": {"dependents": 0, "binaries": 0, "shared": 0}}
    found = reach(start)
    deps = [{"name": name[i], "distance": dist, "fanIn": len(reach(i)), "shared": shared(name[i], len(reach(i))), "binaries": binaries(i)} for i, dist in found.items()]
    deps.sort(key=lambda r: (r["distance"], r["name"]))
    bins = [{"crate": crate, "target": t} for t in binaries(start)] + [{"crate": r["name"], "target": t} for r in deps for t in r["binaries"]]
    return {"found": True, "shared": shared(crate, len(found)), "fanIn": len(found), "dependents": deps, "binaries": bins, "counts": {"dependents": len(deps), "binaries": len(bins), "shared": sum(1 for r in deps if r["shared"])}}


print(json.dumps({q: report(q) for q in corpus["queries"]}))
