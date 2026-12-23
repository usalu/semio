"""📊️ Self-time and total-time summary of CDP .cpuprofile files. Usage: python3 <this file> <profile>..."""
import json, sys, collections
for path in sys.argv[1:]:
    p = json.load(open(path))
    nodes = {n["id"]: n for n in p["nodes"]}
    parent = {c: n["id"] for n in p["nodes"] for c in n.get("children", [])}
    self_time, total_time, sum_ = collections.Counter(), collections.Counter(), 0
    def key(i):
        f = nodes[i]["callFrame"]
        return f'{f["functionName"][:160] or "(anon)"} @{f["url"][-50:]}:{f["lineNumber"]}'
    for i, d in zip(p["samples"], p["timeDeltas"]):
        sum_ += d
        self_time[key(i)] += d
        seen, j = set(), i
        while j is not None:
            k = key(j)
            if k not in seen:
                total_time[k] += d
                seen.add(k)
            j = parent.get(j)
    idle = sum(v for k, v in self_time.items() if k.startswith("(idle)") or k.startswith("(program)"))
    print(f"== {path.split('/')[-1]} total {sum_/1e6:.1f}s busy {(sum_-idle)/1e6:.1f}s")
    if sum_ - idle < sum_ * 0.05:
        continue
    for title, c in (("self", self_time), ("total", total_time)):
        print(f" -- {title}")
        for k, v in c.most_common(25):
            print(f"  {v/1e6:7.2f}  {k}")
