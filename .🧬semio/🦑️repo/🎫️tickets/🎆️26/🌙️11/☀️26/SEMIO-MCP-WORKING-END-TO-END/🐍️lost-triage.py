"""🧯️ Dry-run (or apply) triage of replica `.cache/f/lost` copies newer than the files now on disk: a path is a restore candidate only when its newest lost copy differs from disk and the disk file was not modified after that copy was lost; every other path is left as it is."""
import collections, hashlib, json, os, sys
ROOT = "/Users/ueli/Documents/semio/"
LOST = ROOT + ".cache/f/lost/"
since, apply = int(sys.argv[1]), len(sys.argv) > 2 and sys.argv[2] == "apply"
skip = ("🗑️generated", ".🧬semio/🦑️repo/🎫️tickets", "Cargo.lock", "node_modules", ".cache/")
newest = {}
for d in os.listdir(LOST):
    try: hlc = int(d.split("-")[0])
    except ValueError: continue
    if hlc < since: continue
    for r, _, fs in os.walk(LOST + d):
        for x in fs:
            p = os.path.join(r, x); rel = p[len(LOST + d) + 1:]
            if any(s in rel for s in skip): continue
            if rel not in newest or newest[rel][0] < hlc: newest[rel] = (hlc, d, p)
sha = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest()
rows = []
for rel, (hlc, d, p) in sorted(newest.items()):
    disk = ROOT + rel
    if not os.path.exists(disk): rows.append(("missing-on-disk", rel, d)); continue
    if sha(disk) == sha(p): rows.append(("same", rel, d)); continue
    if os.path.getmtime(disk) * 1000 > hlc: rows.append(("disk-newer-kept", rel, d)); continue
    rows.append(("restore" if apply else "would-restore", rel, d))
    if apply:
        t = disk + ".lost-restore"; open(t, "wb").write(open(p, "rb").read()); os.replace(t, disk)
print(collections.Counter(r[0] for r in rows))
for k, rel, d in rows:
    if k in ("would-restore", "restore", "missing-on-disk"): print(k, d, rel)
