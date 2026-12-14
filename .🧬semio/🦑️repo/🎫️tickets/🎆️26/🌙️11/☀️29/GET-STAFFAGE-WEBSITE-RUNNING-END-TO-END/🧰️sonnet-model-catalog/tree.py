"""Top-down call tree of a bun .cpuprofile pruned to the nodes above a share: python3 tree.py <file> [minPercent] [maxDepth]"""
import json, sys, urllib.parse, re
p = json.load(open(sys.argv[1]))
mn = float(sys.argv[2] if len(sys.argv) > 2 else 1.5) / 100
md = int(sys.argv[3] if len(sys.argv) > 3 else 30)
nodes = {n["id"]: n for n in p["nodes"]}
selfc = {}
total = 0
td = p["timeDeltas"]
for i, s in enumerate(p["samples"]):
    dt = td[i + 1] if i + 1 < len(td) else td[i]
    selfc[s] = selfc.get(s, 0) + dt
    total += dt
incl = {}
def s(i):
    t = selfc.get(i, 0)
    for c in nodes[i].get("children", []): t += s(c)
    incl[i] = t
    return t
sys.setrecursionlimit(100000)
root = p["nodes"][0]["id"]
s(root)
def label(n):
    cf = n["callFrame"]
    u = urllib.parse.unquote(cf["url"])
    u = re.sub(r"^.*/(🔨️modules|🧰️framework|node_modules|🧪️tests)/", r"\1/", u)[-62:]
    return f'{cf["functionName"] or "(anon)"} {u}:{cf["lineNumber"] + 1}'
def walk(i, d):
    t = incl[i]
    if t < mn * total or d > md: return
    print("  " * min(d, 26) + f"{t/1e6:.1f}s {100*t/total:.1f}% {label(nodes[i])}")
    for c in sorted(nodes[i].get("children", []), key=lambda c: -incl.get(c, 0)): walk(c, d + 1)
walk(root, 0)
