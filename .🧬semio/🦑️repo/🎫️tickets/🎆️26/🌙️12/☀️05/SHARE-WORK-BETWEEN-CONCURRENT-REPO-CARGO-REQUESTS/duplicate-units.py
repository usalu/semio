"""🔍 Classifies duplicate unit compiles in unit-cache lookup logs: same crate compiled under several keys (and why), and same key missed in several lanes within a window."""
import json, sys, collections
rows = []
for path in sys.argv[1:]:
    for line in open(path):
        try: rows.append(json.loads(line))
        except Exception: pass
rows.sort(key=lambda r: r["atMs"])
misses = [r for r in rows if r.get("outcome") == "miss"]
print("lookups", len(rows), "misses", len(misses), "lanes", len({r["lane"] for r in rows}))
by_key = collections.defaultdict(list)
for r in misses: by_key[r["key"]].append(r)
same_key_multi = {k: v for k, v in by_key.items() if len({r["lane"] for r in v}) > 1}
print("same key missed in >1 lane:", len(same_key_multi), "extra compiles", sum(len(v) - 1 for v in same_key_multi.values()))
by_crate = collections.defaultdict(list)
for r in misses: by_crate[(r["crate"], r.get("values", {}).get("args.target", "host"), " ".join(t for t in r.get("values", {}).get("args.kind", "").split() if t.startswith("--crate-type")))].append(r)
diff = collections.Counter(); multi = 0; extra = 0
for crate, v in by_crate.items():
    keys = {}
    for r in v: keys.setdefault(r["key"], r)
    if len(keys) < 2: continue
    multi += 1; extra += len(keys) - 1
    reps = list(keys.values())
    for comp in set().union(*(set(r["components"]) for r in reps)):
        vals = {r["components"].get(comp) for r in reps}
        if len(vals) > 1: diff[comp.split(":")[0] if comp.startswith("extern:") else comp] += 1
print("crates (crate,target,type) missed under >1 key:", multi, "extra keys", extra)
print("differing components (count of crates):")
for comp, n in diff.most_common(25): print(f"  {n:5d} {comp}")

examples = collections.Counter()
for crate, v in by_crate.items():
    keys = {}
    for r in v: keys.setdefault(r["key"], r)
    if len(keys) >= 2:
        reps = list(keys.values())
        for name in ("args.cfg", "args.codegen", "args.kind"):
            vals = {r.get("values", {}).get(name) for r in reps}
            if len(vals) > 1: examples[name] += 1
print("value-level diffs:", dict(examples))
