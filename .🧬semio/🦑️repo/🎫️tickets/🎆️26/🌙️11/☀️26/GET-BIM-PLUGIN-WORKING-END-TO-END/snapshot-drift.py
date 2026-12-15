"""🧭 Compares the local shared tree with the newest group snapshot manifest of the replica store."""
import hashlib, json, os, sys, glob, collections
root, store = sys.argv[1], sys.argv[2]
prefixes = tuple(sys.argv[3:]) or ("",)
snap = max(glob.glob(f"{store}/v1/snapshots/g1-server/*.json"), key=os.path.getmtime)
manifest = json.load(open(snap))["manifest"]
counts, examples = collections.Counter(), collections.defaultdict(list)
for path, entry in manifest.items():
    if not path.startswith(prefixes): continue
    local = os.path.join(root, path)
    if entry["operation"] == "delete":
        state = "deleted-but-present" if os.path.isfile(local) else "ok"
    elif not os.path.isfile(local):
        state = "missing"
    else:
        state = "ok" if hashlib.sha256(open(local, "rb").read()).hexdigest() == entry["sha256"] else "differs"
    counts[state] += 1
    if state != "ok" and len(examples[state]) < 15: examples[state].append(path)
print(json.dumps({"snapshot": os.path.basename(snap), "counts": counts, "examples": examples}, ensure_ascii=False, indent=1))
