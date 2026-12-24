"""🖥️ What the page's own thread does in a browser trace: own time by function with its source line, and the time below chosen functions. usage: python3 -I page.py <trace.json> <actions in it>"""
import json, sys
from collections import Counter, defaultdict
from urllib.parse import unquote
ev, n = json.load(open(sys.argv[1]))["traceEvents"], int(sys.argv[2])
th = defaultdict(list)
for e in ev:
    if e["name"] == "ProfileChunk": th[(e["pid"], e["id"])].append(e)
def name(f): return (f["functionName"] or "(anonymous)") + " " + "/".join(unquote(f.get("url", "")).split("?")[0].split("/")[-2:]) + (":" + str(f.get("lineNumber", 0)) if f.get("url") else "")
best = None
for chunks in th.values():
    nodes, samples = {}, []
    for c in chunks:
        d = c["args"]["data"]
        for x in d.get("cpuProfile", {}).get("nodes", []): nodes[x["id"]] = x
        samples += list(zip(d.get("cpuProfile", {}).get("samples", []), d.get("timeDeltas", [])))
    names = {x["callFrame"]["functionName"] for x in nodes.values()}
    if "performWorkOnRoot" in names or "getBoundingClientRect" in names:
        if best is None or len(samples) > len(best[1]): best = (nodes, samples)
nodes, samples = best
own, below, total = Counter(), Counter(), 0
memo = {}
def path(i):
    if i not in memo: x = nodes[i]; memo[i] = (path(x["parent"]) if x.get("parent") in nodes else ()) + (name(x["callFrame"]),)
    return memo[i]
for i, d in samples:
    p = path(i)
    if p[-1].startswith(("(idle)", "(root)")): continue
    total += d; own[p[-1]] += d
    for x in set(p): below[x] += d
print(f"page thread {total / 1000 / n:.0f} ms per action")
print("OWN"); [print(f"{v / 1000 / n:7.1f}  {k[:120]}") for k, v in own.most_common(22)]
print("BELOW"); [print(f"{v / 1000 / n:7.1f}  {k[:120]}") for k, v in below.most_common(170) if not k.startswith("(") and "react-dom" not in k][:70]
