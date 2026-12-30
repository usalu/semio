"""⏱️ Self and total time per function of a V8 .cpuprofile."""
import json, sys, collections
p = json.load(open(sys.argv[1]))
nodes = {n["id"]: n for n in p["nodes"]}
self = collections.Counter()
for s, d in zip(p["samples"], p["timeDeltas"]):
    self[s] += d
parent = {c: n["id"] for n in p["nodes"] for c in n.get("children", [])}
own, total = collections.Counter(), collections.Counter()
def name(n):
    f = nodes[n]["callFrame"]
    return f'{f["functionName"] or "(anon)"} {f["url"].split("modules/")[-1].split("/🟦")[0]}:{f["lineNumber"]+1}'
for i, t in self.items():
    own[name(i)] += t
    seen, at = set(), i
    while at is not None:
        k = name(at)
        if k not in seen:
            total[k] += t
            seen.add(k)
        at = parent.get(at)
for title, c in (("SELF", own), ("TOTAL", total)):
    print(title)
    for k, v in c.most_common(int(sys.argv[2]) if len(sys.argv) > 2 else 30):
        print(f"{v/1000:9.0f} ms  {k}")
