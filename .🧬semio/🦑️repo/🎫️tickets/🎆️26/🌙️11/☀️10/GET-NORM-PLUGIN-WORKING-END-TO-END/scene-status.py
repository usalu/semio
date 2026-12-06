import hashlib, json, glob, os, sys
for name in sys.argv[1:]:
    root = ".cache/b/o/m/tests/" + hashlib.sha256(("norm/" + name).encode()).hexdigest()[:24]
    files = sorted(glob.glob(root + "/*/reports/latest/📤️results.jsonl"), key=os.path.getmtime)
    print("==", name, "no results" if not files else "")
    if not files: continue
    for line in open(files[-1], encoding="utf8"):
        r = json.loads(line)
        print(" ", r["scenario"], r["status"], "; ".join(d["message"][:260] for d in r["diagnostics"]))
