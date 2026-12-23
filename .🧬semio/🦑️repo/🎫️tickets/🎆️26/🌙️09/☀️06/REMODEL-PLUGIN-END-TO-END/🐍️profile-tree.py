"""🌳️ Inclusive-time call tree of a CDP .cpuprofile. Usage: python3 <this file> <profile> [minimum share]."""
import json, sys, collections
p = json.load(open(sys.argv[1]))
nodes = {n["id"]: n for n in p["nodes"]}
own = collections.Counter()
for i, d in zip(p["samples"], p["timeDeltas"]):
    own[i] += d
def total(i):
    nodes[i]["t"] = own[i] + sum(total(c) for c in nodes[i].get("children", []))
    return nodes[i]["t"]
sys.setrecursionlimit(100000)
root = p["nodes"][0]["id"]
everything = total(root)
floor = float(sys.argv[2]) if len(sys.argv) > 2 else 0.03
def show(i, depth):
    f = nodes[i]["callFrame"]
    print(f'{" " * min(depth, 60)}{nodes[i]["t"]/1e6:.2f} {f["functionName"] or "(anon)"}')
    for c in sorted(nodes[i].get("children", []), key=lambda c: -nodes[c]["t"]):
        if nodes[c]["t"] >= everything * floor:
            show(c, depth + 1)
show(root, 0)
