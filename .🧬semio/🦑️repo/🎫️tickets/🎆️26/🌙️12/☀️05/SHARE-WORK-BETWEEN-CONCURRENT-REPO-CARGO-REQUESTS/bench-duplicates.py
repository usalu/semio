"""🔎 Classifies the unit compiles of one two-agent bench run inside its own window: same-lane repeats (one invocation building a crate for the target and as a host build dependency) versus cross-lane duplicates (two concurrent invocations compiling the same crate), with the key components that differ.
usage: bench-duplicates.py <bench.json> <lookups.jsonl>"""
import json, os, sys, collections
bench = json.load(open(sys.argv[1]))
end = os.path.getmtime(sys.argv[1]) * 1000; start = end - bench["wallMs"] - 2000
lanes = set(bench["lanes"])
rows = [json.loads(l) for l in open(sys.argv[2]) if l.strip()]
rows = sorted([r for r in rows if r["lane"] in lanes and start <= r["atMs"] <= end], key=lambda r: r["atMs"])
miss = [r for r in rows if r.get("outcome") == "miss"]
g = collections.defaultdict(list)
for r in miss: g[(r["crate"], r.get("values", {}).get("args.target", "host"))].append(r)
cross = collections.Counter(); same = 0; crossn = 0
for v in g.values():
    for i, a in enumerate(v):
        for c in v[i + 1:]:
            if c["lane"] == a["lane"]: same += 1; continue
            crossn += 1
            d = sorted(x for x in set(a["components"]) | set(c["components"]) if a["components"].get(x) != c["components"].get(x) and not x.startswith(("extern:", "env:CARGO_PKG")))
            cross[",".join(d) or ("identical-key" if a["key"] == c["key"] else "extern-only")] += 1
print(json.dumps({"mode": bench["mode"], "window_min": round((end - start) / 60000, 1), "lookups": len(rows), "hits": sum(r.get("outcome") == "hit" for r in rows), "compiles": len(miss), "lanes": sorted({r["lane"] for r in miss}), "sameLaneRepeats": same, "crossLaneDuplicates": crossn, "crossLaneCauses": cross.most_common(8)}))
