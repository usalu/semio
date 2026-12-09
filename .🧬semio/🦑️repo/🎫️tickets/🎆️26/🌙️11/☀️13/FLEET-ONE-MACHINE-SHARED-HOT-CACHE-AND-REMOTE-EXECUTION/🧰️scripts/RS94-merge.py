import sys, os, json, hashlib, subprocess, shutil
ONLY = os.environ.get("RS94_ONLY")
# usage: RS94-merge.py merge <stagedir> <tipdir> <workdir> | apply <stagedir> <tipdir> <workdir>
mode, sd, tip, wd = sys.argv[1:5]
st = json.load(open(sd + "/stage.json"))
tb = json.load(open(tip + "/bases.json"))
def sha(p): return hashlib.sha256(open(p, "rb").read()).hexdigest()
def wr(p, data):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    t = p + ".tmp"; open(t, "wb").write(data); os.replace(t, p)
if mode == "merge":
    for f, b in st["bases"].items():
        t = tb.get(f)
        tree = sd + "/tree/" + f
        if not os.path.exists(tree):
            print("TREE-MISSING", f); continue
        if b == t: print("same", f); continue
        if t is None:
            print("TIP-ABSENT(base %s)" % b, f); continue
        theirs = tip + "/" + f
        if b is None:
            print("NEWFILE-EXISTS-ON-TIP", f); continue
        bp = sd + "/base/" + b
        if not os.path.exists(bp): print("NO-BASE-BLOB", f); continue
        out = wd + "/" + f
        r = subprocess.run(["git", "merge-file", "-p", "-L", "stage", "-L", "base", "-L", "live", tree, bp, theirs], capture_output=True)
        wr(out, r.stdout)
        print("CONFLICTS=%d" % r.returncode if r.returncode else "clean", f)
elif mode == "apply":
    for f, b in st["bases"].items():
        t = tb.get(f)
        if b == t: continue
        if ONLY and ONLY not in f: continue
        w = wd + "/" + f
        if not os.path.exists(w): print("skip-no-work", f); continue
        data = open(w, "rb").read()
        if b"<<<<<<< stage" in data: print("STILL-CONFLICT", f); sys.exit(1)
    for f, b in st["bases"].items():
        t = tb.get(f)
        if b == t: continue
        if ONLY and ONLY not in f: continue
        w = wd + "/" + f
        if not os.path.exists(w): continue
        wr(sd + "/tree/" + f, open(w, "rb").read())
        if t is not None:
            wr(sd + "/base/" + t, open(tip + "/" + f, "rb").read())
        st["bases"][f] = t
        print("applied", f)
    wr(sd + "/stage.json", (json.dumps(st, indent=1, ensure_ascii=False)).encode())
