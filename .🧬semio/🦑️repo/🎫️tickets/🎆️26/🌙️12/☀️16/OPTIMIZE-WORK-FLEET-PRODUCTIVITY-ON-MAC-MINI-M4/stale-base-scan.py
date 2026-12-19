import json, sys, glob, collections
root = "/Users/Shared/semio-store/v1/origins"
paths = collections.defaultdict(list)
for f in glob.glob(f"{root}/*/segments/*.jsonl"):
    with open(f, "rb") as h:
        for line in h:
            if b'"path":".git/' in line or b'"path":".cache/' in line:
                continue
            try:
                e = json.loads(line)
            except Exception:
                continue
            op = e.get("operation")
            if op not in ("put", "delete", "link"):
                continue
            p, c, o = e["hlc"].split("-", 2)
            paths[e["path"]].append(((int(p), int(c), o), op, e.get("sha256") if op == "put" else None, e.get("base"), e.get("reassert") is True, o))
cat = collections.Counter()
rows = collections.defaultdict(list)
for path, ev in paths.items():
    ev.sort(key=lambda x: x[0])
    head = None
    seen = []
    genuine = None
    gen_set = False
    prev_reassert = False
    prev_origin = None
    last_head_event = None
    for i, (hlc, op, sha, base, reassert, origin) in enumerate(ev):
        last = i == len(ev) - 1
        kinds = []
        if op == "put" and head is not None and sha != head:
            older = sha in seen
            if base != head and older: kinds.append("strict: base is not the previous head and content is an older head")
            if reassert and older:
                kinds.append("reassert-older (all)")
                kinds.append("reassert-older, restores the newest authored content (benign)" if sha == genuine else "reassert-older, over an authored head (REGRESSION)")
            if reassert and not older: kinds.append("reassert of never-seen content")
            if not reassert and base != head and not older and base in seen: kinds.append("new content on a superseded base (the m03 shape)")
            if not reassert and base == head and older: kinds.append("revert on the head (deliberate or unproven)")
        if last:
            for k in kinds:
                cat[k] += 1
                rows[k].append((path, hlc[0], origin, len(ev)))
        if op == "put":
            if head is not None and sha != head and head not in seen: seen.append(head)
            head = sha
            if not reassert: genuine = sha
        else:
            if head is not None and head not in seen: seen.append(head)
            head = None
            genuine = None
out = {"paths": len(paths), "heads": dict(cat), "top": {k: v[:15] for k, v in ((k, sorted(r, key=lambda x: -x[1])) for k, r in rows.items())}}
json.dump(out, sys.stdout, ensure_ascii=False, indent=1)
